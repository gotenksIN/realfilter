//! The window in OpenCode's desktop design language: a sidebar of pages beside an inset
//! panel of titled cards, each row a setting with its control on the right.

use rune::{Align, Color, Cx, El, ScrollSpec, TextStyle, col, el, icon, row, spacer, text};
use rune_kit::{
    Button, ButtonVariant, Callout, ControlSize, IconButton, IconButtonVariant, Kit, Slider, Switch,
};
use rune_theme_opencode::icons as oc;

use crate::app::{App, PAGES, Page, Status};
use crate::effects::{Kind, Setting, Value};

const SIDEBAR_W: f32 = 232.0;
/// The side of a small icon button, kept empty at the default so the slider does not shift.
const RESET_W: f32 = 20.0;
const TITLE: TextStyle = TextStyle::new(15.0, 640.0).lh(22.0);
const SECTION: TextStyle = TextStyle::new(13.0, 530.0).lh(16.0);
const BRAND: TextStyle = TextStyle::new(14.0, 640.0).lh(20.0);

pub fn view(s: &App, cx: &mut Cx<App>) -> El {
    let k = rune_theme_opencode::kit(cx.system_dark());
    let hair = 1.0 / cx.env().scale;
    let body = row()
        .key("window")
        .w_full()
        .h_full()
        .fill(k.c.page)
        .child(sidebar(s, k))
        .child(panel(s, k, hair));
    rune_kit::root(body, Vec::new())
}

fn sidebar(s: &App, k: &Kit) -> El {
    let c = &k.c;
    let mut nav = col().key("nav").w_full().gap(2.0);
    for p in PAGES {
        let selected = p == s.page;
        let glyph = match p {
            Page::Effects => &oc::OUTLINE_SLIDERS,
        };
        nav = nav.child(
            row()
                .key(format!("nav-{}", p.id()))
                .role("tab")
                .label(p.title())
                .checked(selected)
                .w_full()
                .h(30.0)
                .px(8.0)
                .gap(8.0)
                .center_y()
                .radius(6.0)
                .fill(if selected {
                    c.layer_03
                } else {
                    Color::TRANSPARENT
                })
                .hover(if selected { c.layer_03 } else { c.hover })
                .on_press(move |s: &mut App| s.page = p)
                .child(icon(glyph, 16.0).key("icon").color(if selected {
                    c.icon_base
                } else {
                    c.icon_muted
                }))
                .child(
                    text(p.title())
                        .key("label")
                        .font(k.ty.ui)
                        .color(if selected { c.text_base } else { c.text_muted }),
                ),
        );
    }
    col()
        .key("sidebar")
        .w(SIDEBAR_W)
        .h_full()
        .px(12.0)
        .pt(20.0)
        .pb(16.0)
        .gap(20.0)
        .child(
            col()
                .key("brand")
                .px(8.0)
                .gap(4.0)
                .child(
                    text("RealFilter")
                        .key("name")
                        .font(BRAND)
                        .color(c.text_base),
                )
                .child(status_line(s, k)),
        )
        .child(nav)
        .child(spacer())
}

fn status_line(s: &App, k: &Kit) -> El {
    let c = &k.c;
    let (dot, label) = match (&s.status, s.restarting) {
        (_, true) => (c.icon_faint, "Restarting PipeWire…"),
        (Status::Checking, _) => (c.icon_faint, "Checking PipeWire…"),
        (Status::Running, _) => (c.success.icon, "Running"),
        (Status::NotLoaded, _) => (c.warning.icon, "Not loaded"),
        (Status::Unavailable(_), _) => (c.danger.icon, "PipeWire unavailable"),
    };
    row()
        .key("status")
        .gap(6.0)
        .center_y()
        .child(el().key("dot").size(7.0, 7.0).radius(3.5).fill(dot))
        .child(text(label).key("text").font(k.ty.small).color(c.text_muted))
}

fn panel(s: &App, k: &Kit, hair: f32) -> El {
    let page = match s.page {
        Page::Effects => effects_page(s, k, hair),
    };
    col()
        .key("panel")
        .grow(1.0)
        .shrink()
        .h_full()
        .my(8.0)
        .mr(8.0)
        .radius(10.0)
        .fill(k.c.bg_base)
        .border(hair, k.c.border_base)
        .clip_rounded(10.0)
        .child(
            col()
                .key("scroll")
                .w_full()
                .h_full()
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(
                    page.key(format!("page-{}", s.page.id()))
                        .w_full()
                        .max_w(720.0)
                        .px(40.0)
                        .pt(32.0)
                        .pb(40.0)
                        .gap(24.0),
                ),
        )
}

fn effects_page(s: &App, k: &Kit, hair: f32) -> El {
    let ns_on = s.effects.get(Setting::Ns).as_bool();
    let mut page = col().child(header(
        k,
        "Effects",
        "Clean up your microphone. Changes apply right away and are saved.",
    ));
    for callout in callouts(s, k) {
        page = page.child(callout);
    }
    page.child(section(
        k,
        hair,
        "cleanup",
        "Noise and echo",
        vec![
            toggle_row(s, k, Setting::Ns, "Noise suppression", "Removes steady background noise such as fans and hum."),
            slider_row(s, k, Setting::NsFloorDb, "Noise floor", "How far noise is turned down. Lower values remove more.", !ns_on),
            toggle_row(s, k, Setting::Aec, "Echo cancellation", "Removes sound from your speakers that the microphone picks up."),
        ],
    ))
    .child(section(
        k,
        hair,
        "tone",
        "Tone and level",
        vec![
            toggle_row(s, k, Setting::Hpf, "High-pass filter", "Cuts low rumble below the cutoff frequency."),
            slider_row(s, k, Setting::GainDb, "Output gain", "Volume added after processing.", false),
        ],
    ))
    .child(section(
        k,
        hair,
        "advanced",
        "Advanced",
        vec![
            slider_row(s, k, Setting::HpfHz, "High-pass cutoff", "Frequency below which the high-pass filter cuts.", false),
            toggle_row(s, k, Setting::DelayEst, "Delay tracking", "Follows the delay between your speakers and the microphone."),
            slider_row(s, k, Setting::EchoTailMs, "Echo tail", "How long an echo can last. Longer suits larger rooms and uses more CPU. Echo cancellation adapts again after a change.", false),
            slider_row(s, k, Setting::EchoFloorDb, "Residual echo floor", "How far leftover echo is turned down.", false),
        ],
    ))
}

fn callouts(s: &App, k: &Kit) -> Vec<El> {
    let mut out = Vec::new();
    match &s.status {
        Status::NotLoaded => out.push(
            Callout::warning()
                .title("RealFilter is not loaded")
                .description("PipeWire is running without RealFilter. Your settings are saved and apply when PipeWire restarts.")
                .action(restart_button(s, k))
                .build(k)
                .key("not-loaded"),
        ),
        Status::Unavailable(e) => out.push(
            Callout::danger()
                .title("Cannot reach PipeWire")
                .description(format!("Your settings are saved but cannot apply now. {e}"))
                .build(k)
                .key("unavailable"),
        ),
        Status::Checking | Status::Running => {}
    }
    if let Some(n) = &s.notice {
        out.push(
            Callout::danger()
                .title("Something went wrong")
                .description(n.clone())
                .build(k)
                .key("notice"),
        );
    }
    out
}

fn restart_button(s: &App, k: &Kit) -> El {
    Button::new(if s.restarting {
        "Restarting…"
    } else {
        "Restart PipeWire"
    })
    .variant(ButtonVariant::Neutral)
    .on_press(|s: &mut App| s.restart())
    .build(k)
    .key("restart")
}

fn header(k: &Kit, title: &str, desc: &str) -> El {
    col()
        .key("header")
        .gap(2.0)
        .child(text(title).key("title").font(TITLE).color(k.c.text_base))
        .child(text(desc).key("desc").font(k.ty.ui).color(k.c.text_muted))
}

/// A titled card of rows with hairlines between them.
fn section(k: &Kit, hair: f32, key: &str, title: &str, rows: Vec<El>) -> El {
    let c = &k.c;
    let mut inner = col().key("rows").w_full();
    let n = rows.len();
    for (i, r) in rows.into_iter().enumerate() {
        inner = inner.child(r);
        if i + 1 < n {
            inner = inner.child(
                el().key(format!("sep{i}"))
                    .h(hair)
                    .w_full()
                    .fill(c.border_base),
            );
        }
    }
    let head = row()
        .key("head")
        .w_full()
        .h(24.0)
        .center_y()
        .child(text(title).key("title").font(SECTION).color(c.text_base));
    col().key(key).w_full().gap(10.0).child(head).child(
        col()
            .key(format!("{key}-card"))
            .w_full()
            .radius(8.0)
            .fill(c.layer_01)
            .border(0.5, c.border_muted)
            .px(16.0)
            .child(inner),
    )
}

fn setting_row(k: &Kit, key: &str, title: &str, desc: &str, control: El) -> El {
    row()
        .key(key)
        .w_full()
        .py(12.0)
        .gap(16.0)
        .center_y()
        .child(
            col()
                .key("copy")
                .grow(1.0)
                .shrink()
                .min_w(0.0)
                .gap(1.0)
                .child(
                    text(title)
                        .key("title")
                        .w_full()
                        .font(k.ty.ui_medium)
                        .color(k.c.text_base),
                )
                .child(
                    text(desc)
                        .key("desc")
                        .w_full()
                        .wrap()
                        .font(k.ty.ui)
                        .color(k.c.text_muted),
                ),
        )
        .child(control)
}

fn toggle_row(s: &App, k: &Kit, setting: Setting, title: &str, desc: &str) -> El {
    let control = Switch::new(s.effects.get(setting).as_bool())
        .label(title)
        .hide_label()
        .on_toggle(move |s: &mut App| s.toggle(setting))
        .build(k)
        .key(format!("{}-switch", setting.key()));
    setting_row(k, setting.key(), title, desc, control)
}

fn slider_row(s: &App, k: &Kit, setting: Setting, title: &str, desc: &str, disabled: bool) -> El {
    let Kind::Range {
        min,
        max,
        step,
        unit,
    } = setting.kind()
    else {
        unreachable!("{setting:?} is a switch")
    };
    let value = s.effects.get(setting).as_num();
    let shown = format_value(value, step, unit);
    let default = setting.default_value();
    let reset = if s.effects.get(setting) == default {
        el().key("reset-slot").size(RESET_W, RESET_W).a11y_hidden()
    } else {
        let default_shown = format_value(default.as_num(), step, unit);
        IconButton::new(&oc::RESET)
            .variant(IconButtonVariant::GhostMuted)
            .control_size(ControlSize::Small)
            .label(format!("Reset {title} to default"))
            .help(format!("Reset to default ({default_shown})"))
            .disabled(disabled)
            .on_press(move |s: &mut App| s.change(setting, default, true))
            .build(k)
            .key(format!("{}-reset", setting.key()))
    };
    let control = row()
        .key("control")
        .gap(12.0)
        .center_y()
        .child(reset)
        .child(
            Slider::new(format!("{}-slider", setting.key()), value)
                .range(min..=max)
                .step(step)
                .label(title)
                .hide_label()
                .value_text(shown.clone())
                .width(180.0)
                .disabled(disabled)
                .on_change(move |s: &mut App, v: f32, done: bool| {
                    s.change(setting, Value::Num(v), done)
                })
                .build(k),
        )
        .child(
            text(shown)
                .key("value")
                .w(64.0)
                .font(k.ty.ui)
                .color(k.c.text_muted)
                .align(Align::End),
        );
    setting_row(k, setting.key(), title, desc, control)
}

fn format_value(v: f32, step: f32, unit: &str) -> String {
    let sign = if unit == "dB" && v > 0.0 { "+" } else { "" };
    if step.fract() == 0.0 {
        format!("{sign}{v:.0} {unit}")
    } else {
        format!("{sign}{v:.1} {unit}")
    }
}
