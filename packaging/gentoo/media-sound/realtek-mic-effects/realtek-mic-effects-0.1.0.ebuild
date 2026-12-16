# The Manifest is intentionally absent: the v0.1.0 release tag does not exist
# yet. After creating the tag, run `pkgdev manifest` or
# `ebuild realtek-mic-effects-0.1.0.ebuild manifest` in this directory.

EAPI=8

CMAKE_BUILD_TYPE=Release

inherit cmake systemd

DESCRIPTION="PipeWire SPA AEC and LV2 noise suppression for Realtek microphone arrays"
HOMEPAGE="https://github.com/gotenksIN/realfilter"
SRC_URI="https://github.com/gotenksIN/realfilter/archive/refs/tags/v${PV}.tar.gz -> ${P}.tar.gz"
S="${WORKDIR}/realfilter-${PV}"

LICENSE="MIT"
SLOT="0"
KEYWORDS="~amd64"

RDEPEND="
	sci-libs/fftw:3.0=[threads]
	media-libs/libsndfile
	>=media-video/pipewire-1.6:=
"
DEPEND="
	${RDEPEND}
	media-libs/lv2
"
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
		-DRMIC_NATIVE_ARCH=OFF
		-DRMIC_SPA_PLUGIN_DIR="$(get_libdir)/spa-0.2/aec"
		-DRMIC_LV2_DIR="$(get_libdir)/lv2"
		-DRMIC_SYSTEMD_USER_UNIT_DIR="$(systemd_get_userunitdir)"
	)

	cmake_src_configure
}

src_install() {
	cmake_src_install
	rm -f "${ED}/usr/share/doc/${PF}/LICENSE"
}
