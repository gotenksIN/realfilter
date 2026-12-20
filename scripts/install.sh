#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BUILD_DIR="${ROOT_DIR}/build"

cd "${ROOT_DIR}"
cmake --preset release
cmake --build --preset release -j"$(nproc)"

SPA_PLUGIN_DIR="$(pkg-config --variable=plugindir libspa-0.2)"
if [[ -z "${SPA_PLUGIN_DIR}" ]]; then
    echo "Failed to resolve libspa-0.2 plugindir via pkg-config." >&2
    exit 1
fi
CONFIG_HOME="${XDG_CONFIG_HOME:-${HOME}/.config}"
SPA_SYS_DIR="${SPA_PLUGIN_DIR}/aec"
LV2_USER_DIR="${HOME}/.lv2"
PW_CONF_DIR="${CONFIG_HOME}/pipewire/pipewire.conf.d"
PW_CONF_SRC="${ROOT_DIR}/config/60-realfilter.conf"
PW_CONF_DST="${PW_CONF_DIR}/60-realfilter.conf"
SYSTEMD_USER_DIR="${CONFIG_HOME}/systemd/user"

echo "Installing LV2 bundle to ${LV2_USER_DIR}/realfilter_ns.lv2"
mkdir -p "${LV2_USER_DIR}"
rm -rf "${LV2_USER_DIR}/realfilter_ns.lv2"
cp -R "${BUILD_DIR}/realfilter_ns.lv2" "${LV2_USER_DIR}/"

# The user copy names itself, so PipeWire skips a packaged drop-in if one is also installed.
PW_CONF_USER="$(sed 's/realfilter.config = system/realfilter.config = user/' "${PW_CONF_SRC}")"
if [[ ! -e "${PW_CONF_DST}" ]]; then
    echo "Installing PipeWire config to ${PW_CONF_DST}"
    mkdir -p "${PW_CONF_DIR}"
    printf '%s\n' "${PW_CONF_USER}" > "${PW_CONF_DST}"
elif [[ "$(cat "${PW_CONF_DST}")" == "${PW_CONF_USER}" ]]; then
    echo "PipeWire config is up to date: ${PW_CONF_DST}"
else
    echo "Preserving existing PipeWire config: ${PW_CONF_DST}"
    echo "Compare against ${PW_CONF_SRC} to pick up new defaults."
fi

echo "Installing sidetone service to ${SYSTEMD_USER_DIR}/realfilter-sidetone.service"
install -Dm644 "${ROOT_DIR}/config/realfilter-sidetone.service" \
    "${SYSTEMD_USER_DIR}/realfilter-sidetone.service"
if systemctl --user show-environment >/dev/null 2>&1; then
    systemctl --user daemon-reload
else
    echo "No systemd user session found. Run 'systemctl --user daemon-reload' after you log in."
fi

SPA_SRC="${BUILD_DIR}/libspa-aec-realfilter.so"
SPA_DST="${SPA_SYS_DIR}/libspa-aec-realfilter.so"
if [[ -w "${SPA_SYS_DIR}" || ( ! -e "${SPA_SYS_DIR}" && -w "${SPA_PLUGIN_DIR}" ) ]]; then
    install -Dm755 "${SPA_SRC}" "${SPA_DST}"
    echo "Installed SPA plugin to ${SPA_DST}"
else
    printf 'System SPA dir (%s) requires root. Run:\n' "${SPA_SYS_DIR}"
    printf '  sudo install -Dm755 %q %q\n' "${SPA_SRC}" "${SPA_DST}"
fi

echo "Done. Restart PipeWire with: systemctl --user restart pipewire pipewire-pulse"
echo "Toggle live mic monitoring with: ${ROOT_DIR}/scripts/sidetone.sh toggle"
