# Upstream CMake rejects compilers other than Clang 23.
%global toolchain clang

Name:           realfilter
Version:        0.3.2
Release:        %autorelease
Summary:        Realtek Audio Console microphone effects for PipeWire
License:        MIT
URL:            https://github.com/gotenksIN/realfilter
Source0:        https://github.com/gotenksIN/realfilter/archive/v%{version}/realfilter-%{version}.tar.gz
# Prebuilt by the release workflow from gui/ with the Rust toolchain it pins.
Source1:        https://github.com/gotenksIN/realfilter/releases/download/v%{version}/realfilter-gui-%{version}-x86_64-linux-gnu
ExclusiveArch:  x86_64

BuildRequires:  cmake
BuildRequires:  clang
BuildRequires:  compiler-rt
BuildRequires:  lld
BuildRequires:  llvm
BuildRequires:  pkgconfig(fftw3f)
BuildRequires:  pkgconfig(libpipewire-0.3) >= 1.6
BuildRequires:  pkgconfig(libspa-0.2)
BuildRequires:  pkgconfig(lv2)
BuildRequires:  pkgconfig(sndfile)
BuildRequires:  systemd-rpm-macros

Requires:       pipewire >= 1.6
Requires:       pipewire-utils
# realfilter-gui loads these with dlopen, so RPM cannot detect them.
Requires:       libwayland-client
Requires:       libxcb
Requires:       libxkbcommon
Requires:       libxkbcommon-x11
Requires:       systemd
# Owns the hicolor icon directories.
Requires:       hicolor-icon-theme

%description
A clean-room Linux port of the Realtek Audio Console microphone effects
for PipeWire. It provides a PipeWire SPA audio.aec plugin, an LV2 noise
suppression plugin, an offline WAV processor, a settings window, and a
sidetone service.

%prep
%autosetup -n realfilter-%{version}

# Upstream enables ThinLTO, CFI, and _FORTIFY_SOURCE=3 only for CMAKE_BUILD_TYPE=Release.
# Fedora's CMake macros supply the release flags and keep the usual -O2.
%conf
%cmake \
    -DCMAKE_BUILD_TYPE=Release \
    -DCMAKE_C_COMPILER=clang-23 \
    -DCMAKE_CXX_COMPILER=clang++-23 \
    -DCMAKE_AR=llvm-ar-23 \
    -DCMAKE_RANLIB=llvm-ranlib-23 \
    -DCMAKE_LINKER_TYPE=LLD \
    -DRF_NATIVE_ARCH=OFF \
    -DRF_LV2_DIR=%{_libdir}/lv2 \
    -DRF_SPA_PLUGIN_DIR=%{_libdir}/spa-0.2/aec \
    -DRF_SYSTEMD_USER_UNIT_DIR=%{_userunitdir} \
    -DRF_GUI_BINARY=%{SOURCE1}

%build
%cmake_build

%install
%cmake_install
# README stays where CMake installed it; the license macro handles LICENSE.
rm -f %{buildroot}%{_pkgdocdir}/LICENSE

%files
%license LICENSE
%dir %{_pkgdocdir}
%{_pkgdocdir}/README.md
%{_libdir}/spa-0.2/aec/libspa-aec-realfilter.so
%{_libdir}/lv2/realfilter_ns.lv2/
%{_bindir}/realfilter-process
%{_bindir}/realfilter-sidetone
%{_bindir}/realfilter-gui
%{_datadir}/applications/io.github.gotenksIN.realfilter.desktop
%{_datadir}/icons/hicolor/scalable/apps/io.github.gotenksIN.realfilter.svg
%{_datadir}/pipewire/pipewire.conf.d/60-realfilter.conf
%{_userunitdir}/realfilter-sidetone.service

%post
%systemd_user_post realfilter-sidetone.service

%preun
%systemd_user_preun realfilter-sidetone.service

%changelog
* Sun Dec 20 2026 Omkar Chandorkar <gotenksIN@aospa.co> - 0.3.2-1
- Depend on hicolor-icon-theme on every distribution

* Sun Dec 20 2026 Omkar Chandorkar <gotenksIN@aospa.co> - 0.3.1-1
- Load RealFilter for every user through a system PipeWire drop-in
- Show Not loaded instead of Cannot reach PipeWire when RealFilter is not loaded

* Sun Dec 20 2026 Omkar Chandorkar <gotenksIN@aospa.co> - 0.3.0-1
- Change every effect setting while PipeWire runs
- Add the realfilter-gui settings window

* Sun Dec 20 2026 Omkar Chandorkar <gotenksIN@aospa.co> - 0.2.0-1
- Rename the project, commands, plugins and config keys to realfilter

* Wed Dec 16 2026 Omkar Chandorkar <gotenksIN@aospa.co> - 0.1.0-1
- Initial package
