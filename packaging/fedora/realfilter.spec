# Upstream CMake rejects compilers other than Clang 23.
%global toolchain clang

Name:           realfilter
Version:        0.2.0
Release:        %autorelease
Summary:        Realtek Audio Console microphone effects for PipeWire
License:        MIT
URL:            https://github.com/gotenksIN/realfilter
Source0:        https://github.com/gotenksIN/realfilter/archive/v%{version}/realfilter-%{version}.tar.gz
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
Requires:       systemd

%description
A clean-room Linux port of the Realtek Audio Console microphone effects
for PipeWire. It provides a PipeWire SPA audio.aec plugin, an LV2 noise
suppression plugin, an offline WAV processor, and a sidetone service.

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
    -DRF_SYSTEMD_USER_UNIT_DIR=%{_userunitdir}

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
%dir %{_datadir}/realfilter
%{_datadir}/realfilter/60-realfilter.conf
%{_userunitdir}/realfilter-sidetone.service

%post
%systemd_user_post realfilter-sidetone.service

%preun
%systemd_user_preun realfilter-sidetone.service

%changelog
* Sun Dec 20 2026 Omkar Chandorkar <gotenksIN@aospa.co> - 0.2.0-1
- Rename the project, commands, plugins and config keys to realfilter

* Wed Dec 16 2026 Omkar Chandorkar <gotenksIN@aospa.co> - 0.1.0-1
- Initial package
