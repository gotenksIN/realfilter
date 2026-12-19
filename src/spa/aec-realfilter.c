/*
 * PipeWire SPA Audio:AEC plugin implementing Realtek-style mic processing:
 * 4th-order 100 Hz HPF + GCC-PHAT bulk delay + Two-path PBFDAF AEC + Bark OM-LSA NS.
 */

#include "rfdsp.h"

#include <errno.h>
#include <stdatomic.h>
#include <stdlib.h>
#include <string.h>

#include <spa/interfaces/audio/aec.h>
#include <spa/param/props.h>
#include <spa/pod/builder.h>
#include <spa/pod/iter.h>
#include <spa/pod/parser.h>
#include <spa/support/log.h>
#include <spa/support/plugin.h>
#include <spa/utils/dict.h>
#include <spa/utils/names.h>
#include <spa/utils/string.h>

SPA_LOG_TOPIC_DEFINE_STATIC(log_topic, "spa.aec.realfilter");
#undef SPA_LOG_TOPIC_DEFAULT
#define SPA_LOG_TOPIC_DEFAULT &log_topic

#define MAX_SCRATCH_FRAMES 16384u

/*
 * Settings that rf_pipeline_set_params can change while audio runs.
 * Bool settings are stored as 0.0f or 1.0f.
 */
enum live_param {
    LIVE_HPF,
    LIVE_AEC,
    LIVE_NS,
    LIVE_NS_FLOOR_DB,
    LIVE_GAIN_DB,
    LIVE_COUNT,
};

struct live_param_info {
    const char *key;
    const char *description;
    bool is_bool;
    float min;
    float max;
};

static const struct live_param_info live_params[LIVE_COUNT] = {
    [LIVE_HPF] = { "realfilter.hpf", "High-pass filter", true, 0.0f, 1.0f },
    [LIVE_AEC] = { "realfilter.aec", "Echo cancellation", true, 0.0f, 1.0f },
    [LIVE_NS] = { "realfilter.ns", "Noise suppression", true, 0.0f, 1.0f },
    [LIVE_NS_FLOOR_DB] = { "realfilter.ns_floor_db", "Noise suppression floor (dB)", false, -48.0f, 0.0f },
    [LIVE_GAIN_DB] = { "realfilter.gain_db", "Output gain (dB)", false, -24.0f, 30.0f },
};

struct impl {
    struct spa_handle handle;
    struct spa_audio_aec aec;

    struct spa_log *log;
    struct spa_hook_list hooks;

    rf_config_t cfg;
    rf_pipeline_t *pipe;

    /*
     * The main thread writes live values, then sets live_dirty with release
     * order. impl_run takes the flag with acquire order before it reads them,
     * so the pipeline is only touched on the audio thread.
     */
    _Atomic float live[LIVE_COUNT];
    atomic_bool live_dirty;

    uint32_t rec_channels;
    uint32_t play_channels;
    uint32_t out_channels;

    float mono_rec_scratch[MAX_SCRATCH_FRAMES];
    float mono_out_scratch[MAX_SCRATCH_FRAMES];
};

static void parse_init_props(struct impl *impl, const struct spa_dict *args) {
    if (!args) return;

    const char *v;
    float val = 0.0f;
    if ((v = spa_dict_lookup(args, "realfilter.hpf_hz")) != nullptr) {
        if (spa_atof(v, &val) && val >= 20.0f && val <= 400.0f) {
            impl->cfg.hpf_cutoff_hz = val;
        }
    }
    if ((v = spa_dict_lookup(args, "realfilter.delay_est")) != nullptr) {
        impl->cfg.enable_delay_est = spa_atob(v);
    }
    if ((v = spa_dict_lookup(args, "realfilter.echo_tail_ms")) != nullptr) {
        if (spa_atof(v, &val) && val >= 20.0f && val <= 256.0f) {
            impl->cfg.echo_tail_ms = val;
        }
    }
    if ((v = spa_dict_lookup(args, "realfilter.echo_floor_db")) != nullptr) {
        if (spa_atof(v, &val) && val >= -60.0f && val <= 0.0f) {
            impl->cfg.echo_floor_db = val;
        }
    }
}

static float live_get(struct impl *impl, enum live_param p) {
    return atomic_load_explicit(&impl->live[p], memory_order_relaxed);
}

static void live_set(struct impl *impl, enum live_param p, float value) {
    atomic_store_explicit(&impl->live[p], value, memory_order_relaxed);
}

static void live_publish(struct impl *impl) {
    atomic_store_explicit(&impl->live_dirty, true, memory_order_release);
}

static int live_find(const char *key) {
    for (int p = 0; p < LIVE_COUNT; ++p) {
        if (spa_streq(key, live_params[p].key)) return p;
    }
    return -1;
}

static bool live_accept(enum live_param p, double value, float *out) {
    const struct live_param_info *info = &live_params[p];
    if (info->is_bool) {
        *out = value != 0.0 ? 1.0f : 0.0f;
        return true;
    }
    if (!(value >= info->min && value <= info->max)) return false;
    *out = (float)value;
    return true;
}

static bool live_parse_string(enum live_param p, const char *str, float *out) {
    if (live_params[p].is_bool) {
        *out = spa_atob(str) ? 1.0f : 0.0f;
        return true;
    }
    float val = 0.0f;
    return spa_atof(str, &val) && live_accept(p, val, out);
}

static bool live_parse_pod(enum live_param p, const struct spa_pod *pod, float *out) {
    bool b;
    int32_t i;
    int64_t l;
    float f;
    double d;
    char str[64];

    if (spa_pod_get_bool(pod, &b) >= 0) {
        return live_params[p].is_bool && live_accept(p, b ? 1.0 : 0.0, out);
    }
    if (spa_pod_get_int(pod, &i) >= 0) return live_accept(p, i, out);
    if (spa_pod_get_long(pod, &l) >= 0) return live_accept(p, (double)l, out);
    if (spa_pod_get_float(pod, &f) >= 0) return live_accept(p, f, out);
    if (spa_pod_get_double(pod, &d) >= 0) return live_accept(p, d, out);
    if (spa_pod_copy_string(pod, sizeof(str), str) >= 0) return live_parse_string(p, str, out);
    return false;
}

static void live_from_cfg(struct impl *impl) {
    live_set(impl, LIVE_HPF, impl->cfg.enable_hpf ? 1.0f : 0.0f);
    live_set(impl, LIVE_AEC, impl->cfg.enable_aec ? 1.0f : 0.0f);
    live_set(impl, LIVE_NS, impl->cfg.enable_ns ? 1.0f : 0.0f);
    live_set(impl, LIVE_NS_FLOOR_DB, impl->cfg.ns_floor_db);
    live_set(impl, LIVE_GAIN_DB, impl->cfg.output_gain_db);
}

static void cfg_from_live(struct impl *impl) {
    impl->cfg.enable_hpf = live_get(impl, LIVE_HPF) != 0.0f;
    impl->cfg.enable_aec = live_get(impl, LIVE_AEC) != 0.0f;
    impl->cfg.enable_ns = live_get(impl, LIVE_NS) != 0.0f;
    impl->cfg.ns_floor_db = live_get(impl, LIVE_NS_FLOOR_DB);
    impl->cfg.output_gain_db = live_get(impl, LIVE_GAIN_DB);
}

static bool live_set_from_dict(struct impl *impl, const struct spa_dict *args) {
    if (!args) return false;
    bool changed = false;
    for (int p = 0; p < LIVE_COUNT; ++p) {
        const char *v = spa_dict_lookup(args, live_params[p].key);
        float val;
        if (v && live_parse_string(p, v, &val)) {
            live_set(impl, p, val);
            changed = true;
        }
    }
    return changed;
}

static void live_apply_pending(struct impl *impl) {
    if (!atomic_exchange_explicit(&impl->live_dirty, false, memory_order_acquire)) return;
    rf_pipeline_set_params(impl->pipe,
                           live_get(impl, LIVE_HPF) != 0.0f,
                           live_get(impl, LIVE_AEC) != 0.0f,
                           live_get(impl, LIVE_NS) != 0.0f,
                           live_get(impl, LIVE_NS_FLOOR_DB),
                           live_get(impl, LIVE_GAIN_DB));
}

static int impl_add_listener(void *object,
                             struct spa_hook *listener,
                             const struct spa_audio_aec_events *events,
                             void *data) {
    struct impl *impl = object;
    spa_hook_list_append(&impl->hooks, listener, events, data);
    return 0;
}

/*
 * Note: spa/interfaces/audio/aec.h names the three info parameters
 * (play_info, rec_info, out_info), but PipeWire's module-echo-cancel
 * actually passes (&rec_info, &out_info, &play_info), matching aec-webrtc.
 */
static int impl_init2(void *object,
                      const struct spa_dict *args,
                      struct spa_audio_info_raw *rec_info,
                      struct spa_audio_info_raw *out_info,
                      struct spa_audio_info_raw *play_info) {
    struct impl *impl = object;

    rf_config_default(&impl->cfg);
    parse_init_props(impl, args);
    live_from_cfg(impl);
    live_set_from_dict(impl, args);
    cfg_from_live(impl);
    atomic_store_explicit(&impl->live_dirty, false, memory_order_relaxed);

    const uint32_t rate = (rec_info && rec_info->rate > 0) ? rec_info->rate
                        : (play_info && play_info->rate > 0) ? play_info->rate
                        : 48000u;
    impl->rec_channels = (rec_info && rec_info->channels > 0) ? rec_info->channels : 1u;
    impl->play_channels = (play_info && play_info->channels > 0) ? play_info->channels : 2u;
    impl->out_channels = (out_info && out_info->channels > 0) ? out_info->channels : impl->rec_channels;

    impl->cfg.sample_rate = rate;
    impl->cfg.ref_channels = impl->play_channels >= 2 ? 2u : 1u;

    if (impl->pipe) {
        rf_pipeline_destroy(impl->pipe);
        impl->pipe = nullptr;
    }
    impl->pipe = rf_pipeline_create(&impl->cfg);
    if (!impl->pipe) {
        spa_log_error(impl->log, "failed to create rfdsp pipeline");
        return -ENOMEM;
    }

    /*
     * Leave aec.latency unset: PipeWire's module-echo-cancel interprets it
     * as a required fixed blocksize, whereas rfdsp handles arbitrary sizes.
     */
    impl->aec.latency = nullptr;

    spa_log_info(impl->log,
                 "init realfilter aec: rate=%u rec_ch=%u play_ch=%u out_ch=%u hpf=%d aec=%d ns=%d tail=%.0fms floor=%.1fdB gain=%.1fdB",
                 rate, impl->rec_channels, impl->play_channels, impl->out_channels,
                 impl->cfg.enable_hpf, impl->cfg.enable_aec, impl->cfg.enable_ns,
                 impl->cfg.echo_tail_ms, impl->cfg.ns_floor_db, impl->cfg.output_gain_db);
    return 0;
}

static int impl_run(void *object,
                    const float *rec[],
                    const float *play[],
                    float *out[],
                    uint32_t n_samples) {
    struct impl *impl = object;
    if (!impl->pipe || !rec || !out || n_samples == 0) {
        return 0;
    }
    live_apply_pending(impl);

    uint32_t offset = 0;
    while (offset < n_samples) {
        const uint32_t chunk = (n_samples - offset > MAX_SCRATCH_FRAMES)
                             ? MAX_SCRATCH_FRAMES
                             : (n_samples - offset);

        const float *rec_mono;
        if (impl->rec_channels > 1) {
            const float inv = 1.0f / (float)impl->rec_channels;
            for (uint32_t i = 0; i < chunk; ++i) {
                float sum = 0.0f;
                for (uint32_t ch = 0; ch < impl->rec_channels; ++ch) {
                    sum += rec[ch] ? rec[ch][offset + i] : 0.0f;
                }
                impl->mono_rec_scratch[i] = sum * inv;
            }
            rec_mono = impl->mono_rec_scratch;
        } else if (rec[0]) {
            rec_mono = rec[0] + offset;
        } else {
            memset(impl->mono_rec_scratch, 0, sizeof(float) * chunk);
            rec_mono = impl->mono_rec_scratch;
        }

        const float *play_ptrs[2] = {nullptr, nullptr};
        if (play) {
            play_ptrs[0] = play[0] ? (play[0] + offset) : nullptr;
            if (impl->play_channels >= 2 && play[1]) {
                play_ptrs[1] = play[1] + offset;
            }
        }

        float *out_target = (impl->out_channels == 1 && out[0])
                          ? (out[0] + offset)
                          : impl->mono_out_scratch;

        rf_pipeline_process(impl->pipe,
                              rec_mono,
                              play ? play_ptrs : nullptr,
                              out_target,
                              chunk);

        if (impl->out_channels > 1 || out_target == impl->mono_out_scratch) {
            for (uint32_t ch = 0; ch < impl->out_channels; ++ch) {
                if (out[ch]) {
                    memcpy(out[ch] + offset, out_target, sizeof(float) * chunk);
                }
            }
        }

        offset += chunk;
    }

    return 0;
}

static int impl_set_props(void *object, const struct spa_dict *args) {
    struct impl *impl = object;
    if (live_set_from_dict(impl, args)) live_publish(impl);
    return 0;
}

static int impl_enum_props(void *object, int index, struct spa_pod_builder *builder) {
    struct impl *impl = object;
    if (!builder) return LIVE_COUNT;
    if (index < 0 || index >= LIVE_COUNT) return 0;

    const struct live_param_info *info = &live_params[index];
    const float cur = live_get(impl, index);
    struct spa_pod_frame f;
    spa_pod_builder_push_object(builder, &f, SPA_TYPE_OBJECT_PropInfo, SPA_PARAM_PropInfo);
    spa_pod_builder_add(builder,
                        SPA_PROP_INFO_name, SPA_POD_String(info->key),
                        SPA_PROP_INFO_description, SPA_POD_String(info->description),
                        SPA_PROP_INFO_params, SPA_POD_Bool(true),
                        0);
    if (info->is_bool) {
        spa_pod_builder_add(builder, SPA_PROP_INFO_type, SPA_POD_CHOICE_Bool(cur != 0.0f), 0);
    } else {
        spa_pod_builder_add(builder,
                            SPA_PROP_INFO_type, SPA_POD_CHOICE_RANGE_Float(cur, info->min, info->max),
                            0);
    }
    spa_pod_builder_pop(builder, &f);
    return 1;
}

static int impl_get_params(void *object, struct spa_pod_builder *builder) {
    struct impl *impl = object;
    if (!builder) return LIVE_COUNT;

    for (int p = 0; p < LIVE_COUNT; ++p) {
        spa_pod_builder_string(builder, live_params[p].key);
        if (live_params[p].is_bool) {
            spa_pod_builder_bool(builder, live_get(impl, p) != 0.0f);
        } else {
            spa_pod_builder_float(builder, live_get(impl, p));
        }
    }
    return LIVE_COUNT;
}

/*
 * module-echo-cancel passes a Struct of key/value pairs, including its own
 * keys such as debug.aec.wav-path, which are skipped here.
 */
static int impl_set_params(void *object, const struct spa_pod *args) {
    struct impl *impl = object;
    struct spa_pod_parser prs;
    struct spa_pod_frame f;

    spa_pod_parser_pod(&prs, args);
    if (spa_pod_parser_push_struct(&prs, &f) < 0) return -EINVAL;

    bool changed = false;
    for (;;) {
        const char *name;
        struct spa_pod *pod;
        if (spa_pod_parser_get_string(&prs, &name) < 0) break;
        if (spa_pod_parser_get_pod(&prs, &pod) < 0) break;

        const int p = live_find(name);
        if (p < 0) continue;
        float val;
        if (live_parse_pod(p, pod, &val)) {
            live_set(impl, p, val);
            changed = true;
        } else {
            spa_log_warn(impl->log, "ignoring invalid value for %s", name);
        }
    }
    if (changed) live_publish(impl);
    return 0;
}

static int impl_activate(void *object) {
    struct impl *impl = object;
    if (impl->pipe) {
        rf_pipeline_reset(impl->pipe);
    }
    return 0;
}

static int impl_deactivate(void *object) {
    struct impl *impl = object;
    if (impl->pipe) {
        rf_pipeline_reset(impl->pipe);
    }
    return 0;
}

static const struct spa_audio_aec_methods impl_aec_methods = {
    SPA_VERSION_AUDIO_AEC_METHODS,
    .add_listener = impl_add_listener,
    .run = impl_run,
    .set_props = impl_set_props,
    .activate = impl_activate,
    .deactivate = impl_deactivate,
    .enum_props = impl_enum_props,
    .get_params = impl_get_params,
    .set_params = impl_set_params,
    .init2 = impl_init2,
};

static int impl_get_interface(struct spa_handle *handle, const char *type, void **iface) {
    struct impl *impl;
    spa_return_val_if_fail(handle != nullptr, -EINVAL);
    spa_return_val_if_fail(iface != nullptr, -EINVAL);

    impl = (struct impl *)handle;
    if (spa_streq(type, SPA_TYPE_INTERFACE_AUDIO_AEC)) {
        *iface = &impl->aec;
        return 0;
    }
    return -ENOTSUP;
}

static int impl_clear(struct spa_handle *handle) {
    struct impl *impl = (struct impl *)handle;
    if (impl->pipe) {
        rf_pipeline_destroy(impl->pipe);
        impl->pipe = nullptr;
    }
    spa_hook_list_clean(&impl->hooks);
    return 0;
}

static size_t impl_get_size(const struct spa_handle_factory *factory, const struct spa_dict *params) {
    return sizeof(struct impl);
}

static int impl_factory_init(const struct spa_handle_factory *factory,
                             struct spa_handle *handle,
                             const struct spa_dict *info,
                             const struct spa_support *support,
                             uint32_t n_support) {
    struct impl *impl;
    spa_return_val_if_fail(factory != nullptr, -EINVAL);
    spa_return_val_if_fail(handle != nullptr, -EINVAL);

    impl = (struct impl *)handle;
    memset(impl, 0, sizeof(*impl));

    impl->handle.version = SPA_VERSION_HANDLE;
    impl->handle.get_interface = impl_get_interface;
    impl->handle.clear = impl_clear;

    impl->log = spa_support_find(support, n_support, SPA_TYPE_INTERFACE_Log);
    spa_hook_list_init(&impl->hooks);

    rf_config_default(&impl->cfg);
    live_from_cfg(impl);

    impl->aec.iface = SPA_INTERFACE_INIT(
        SPA_TYPE_INTERFACE_AUDIO_AEC,
        SPA_VERSION_AUDIO_AEC,
        &impl_aec_methods, impl);
    impl->aec.name = "realfilter";
    impl->aec.info = nullptr;
    impl->aec.latency = nullptr;

    return 0;
}

static const struct spa_interface_info impl_interfaces[] = {
    { SPA_TYPE_INTERFACE_AUDIO_AEC },
};

static int impl_enum_interface_info(const struct spa_handle_factory *factory,
                                    const struct spa_interface_info **info,
                                    uint32_t *index) {
    spa_return_val_if_fail(factory != nullptr, -EINVAL);
    spa_return_val_if_fail(info != nullptr, -EINVAL);
    spa_return_val_if_fail(index != nullptr, -EINVAL);

    if (*index >= SPA_N_ELEMENTS(impl_interfaces))
        return 0;
    *info = &impl_interfaces[(*index)++];
    return 1;
}

static const struct spa_dict_item impl_factory_info_items[] = {
    { SPA_KEY_FACTORY_AUTHOR, "realfilter" },
    { SPA_KEY_FACTORY_DESCRIPTION, "Clean-room Realtek-style PBFDAF AEC + OM-LSA Noise Suppression" },
};

static const struct spa_dict impl_factory_info = SPA_DICT_INIT_ARRAY(impl_factory_info_items);

static const struct spa_handle_factory spa_aec_realfilter_factory = {
    SPA_VERSION_HANDLE_FACTORY,
    .name = SPA_NAME_AEC,
    .info = &impl_factory_info,
    .get_size = impl_get_size,
    .init = impl_factory_init,
    .enum_interface_info = impl_enum_interface_info,
};

SPA_LOG_TOPIC_ENUM_DEFINE_REGISTERED;

SPA_EXPORT
int spa_handle_factory_enum(const struct spa_handle_factory **factory, uint32_t *index) {
    spa_return_val_if_fail(factory != nullptr, -EINVAL);
    spa_return_val_if_fail(index != nullptr, -EINVAL);

    switch (*index) {
    case 0:
        *factory = &spa_aec_realfilter_factory;
        break;
    default:
        return 0;
    }
    (*index)++;
    return 1;
}
