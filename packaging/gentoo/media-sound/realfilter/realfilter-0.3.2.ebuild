# The Manifest is intentionally absent: the v0.3.2 release tag does not exist
# yet. After creating the tag, run `pkgdev manifest` or
# `ebuild realfilter-0.3.2.ebuild manifest` in this directory.

EAPI=8

CMAKE_BUILD_TYPE=Release

inherit cmake systemd xdg

DESCRIPTION="PipeWire SPA AEC and LV2 noise suppression for Realtek microphone arrays"
HOMEPAGE="https://github.com/gotenksIN/realfilter"
SRC_URI="
	https://github.com/gotenksIN/realfilter/archive/refs/tags/v${PV}.tar.gz -> ${P}.tar.gz
	https://github.com/gotenksIN/realfilter/releases/download/v${PV}/realfilter-gui-${PV}-x86_64-linux-gnu -> realfilter-gui-${PV}
"
S="${WORKDIR}/realfilter-${PV}"

LICENSE="MIT"
SLOT="0"
KEYWORDS="~amd64"

RDEPEND="
	sci-libs/fftw:3.0=[threads]
	media-libs/libsndfile
	>=media-video/pipewire-1.6:=
	dev-libs/wayland
	x11-libs/libxcb
	x11-libs/libxkbcommon[X]
	x11-themes/hicolor-icon-theme
"
DEPEND="
	${RDEPEND}
	media-libs/lv2
"
# realfilter-gui is prebuilt by the release workflow from gui/.
QA_PREBUILT="usr/bin/realfilter-gui"

BDEPEND="
	>=dev-build/cmake-3.31
	virtual/pkgconfig
	app-alternatives/ninja
	llvm-core/clang:23
	llvm-core/lld:23
	llvm-core/llvm:23
	llvm-runtimes/compiler-rt-sanitizers:23[cfi]
"

src_configure() {
	local llvm_bin="${BROOT}/usr/lib/llvm/23/bin"
	export PATH="${llvm_bin}:${PATH}"
	export CC=clang-23
	export CXX=clang++-23
	export AR=llvm-ar
	export RANLIB=llvm-ranlib

	local mycmakeargs=(
		-DCMAKE_LINKER_TYPE=LLD
		-DCMAKE_CXX_SCAN_FOR_MODULES=OFF
		-DRF_NATIVE_ARCH=OFF
		-DRF_SPA_PLUGIN_DIR="$(get_libdir)/spa-0.2/aec"
		-DRF_LV2_DIR="$(get_libdir)/lv2"
		-DRF_SYSTEMD_USER_UNIT_DIR="$(systemd_get_userunitdir)"
		-DRF_GUI_BINARY="${DISTDIR}/realfilter-gui-${PV}"
	)

	cmake_src_configure
}

src_install() {
	cmake_src_install
	rm -f "${ED}/usr/share/doc/${PF}/LICENSE"
}
