{
  lib,
  llvmPackages_23,
  cmake,
  ninja,
  pkg-config,
  fftwFloat,
  libsndfile,
  pipewire,
  lv2,
  realfilter-gui,
  src,
}:

llvmPackages_23.stdenv.mkDerivation {
  pname = "realfilter";
  version = "0.3.1";

  inherit src;

  strictDeps = true;

  nativeBuildInputs = [
    cmake
    ninja
    pkg-config
    llvmPackages_23.llvm
    llvmPackages_23.bintools
  ];

  buildInputs = [
    fftwFloat
    libsndfile
    pipewire
    lv2
  ];

  cmakeFlags = [
    "-DCMAKE_BUILD_TYPE=Release"
    "-DCMAKE_C_COMPILER=${llvmPackages_23.clang}/bin/clang"
    "-DCMAKE_CXX_COMPILER=${llvmPackages_23.clang}/bin/clang++"
    "-DCMAKE_AR=${llvmPackages_23.llvm}/bin/llvm-ar"
    "-DCMAKE_RANLIB=${llvmPackages_23.llvm}/bin/llvm-ranlib"
    "-DCMAKE_LINKER_TYPE=LLD"
    "-DCMAKE_CXX_SCAN_FOR_MODULES=OFF"
    "-DRF_NATIVE_ARCH=OFF"
    "-DRF_SPA_PLUGIN_DIR=${placeholder "out"}/lib/spa-0.2/aec"
    "-DRF_LV2_DIR=lib/lv2"
    "-DRF_GUI_BINARY=${lib.getExe realfilter-gui}"
  ];

  postPatch = ''
    substituteInPlace config/realfilter-sidetone.service \
      --replace-fail "/usr/bin/pw-loopback" "${lib.getExe' pipewire "pw-loopback"}"
  '';

  meta = {
    description = "Realtek-style microphone effects for PipeWire";
    homepage = "https://github.com/gotenksIN/realfilter";
    license = lib.licenses.mit;
    maintainers = [
      {
        name = "Omkar Chandorkar";
        email = "gotenksIN@aospa.co";
        github = "gotenksIN";
        githubId = 37974264;
      }
    ];
    platforms = [ "x86_64-linux" ];
    mainProgram = "realfilter-process";
  };
}
