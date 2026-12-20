{
  lib,
  rustPlatform,
  makeWrapper,
  libxkbcommon,
  libxcb,
  wayland,
  vulkan-loader,
  pipewire,
  src,
}:

rustPlatform.buildRustPackage {
  pname = "realfilter-gui";
  version = "0.2.0";

  src = "${src}/gui";

  cargoHash = "sha256-TjKQdUTssui4LH71bECNYUlUCyqlCjQIxsHjadXrNyQ=";

  nativeBuildInputs = [ makeWrapper ];

  # Rune loads these with dlopen, so they go on the binary's runpath rather than its NEEDED list.
  postFixup = ''
    patchelf --add-rpath ${
      lib.makeLibraryPath [
        libxkbcommon
        libxcb
        wayland
        vulkan-loader
      ]
    } $out/bin/realfilter-gui
    wrapProgram $out/bin/realfilter-gui --suffix PATH : ${lib.makeBinPath [ pipewire ]}
  '';

  meta = {
    description = "Settings window for RealFilter";
    homepage = "https://github.com/gotenksIN/realfilter";
    license = lib.licenses.mit;
    platforms = [ "x86_64-linux" ];
    mainProgram = "realfilter-gui";
  };
}
