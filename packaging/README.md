# Packaging

This tree holds downstream packaging recipes for `realfilter`.
Use the recipe for your distribution.
Keep its build and install rules aligned with `CMakeLists.txt`.

## Maintainer

Use `Omkar Chandorkar <gotenksIN@aospa.co>` as the package maintainer in every recipe.
Git history supplies this identity, and `LICENSE` confirms the name.
The recipes use it in `debian/control`, `debian/changelog`, the Arch and Alpine `Maintainer` headers, the Fedora `%changelog`, Gentoo `metadata.xml`, and the Nix `meta.maintainers` entry.

## Included recipes

- **Arch:** `packaging/arch/PKGBUILD` builds the `realfilter` package from the tagged source archive for the AUR.
  `packaging/arch-bin/PKGBUILD` is the `realfilter-bin` AUR package, which installs the Arch package from the GitHub release.
- **Debian and Ubuntu:** The shared top-level `debian/` tree targets Debian unstable/testing.
  Ubuntu uses the same tree.
  Read `packaging/ubuntu/README.md` before building for an Ubuntu series.
- **Fedora 45+:** `packaging/fedora/realfilter.spec` builds the x86_64 RPM from the tagged source archive.
  It uses the systemd RPM macros.
- **Alpine edge:** `packaging/alpine/APKBUILD` builds the core package with `clang23`, `lld23`, and `llvm23`.
  Alpine uses OpenRC, so the package removes the systemd user unit and the `realfilter-sidetone` wrapper.
  A one-off `pw-loopback -C realfilter_source` command still works for live monitoring.
- **NixOS:** `flake.nix` exposes the package, an overlay, and `nixosModules.default`.
  The flake uses `packaging/nix/package.nix` and `packaging/nix/module.nix`.
  The module enables nothing by default.
  Opt in to the effects with `services.realfilter.enable = true`.
  Opt in to sidetone with `services.realfilter.sidetone.enable = true` instead of running `realfilter-sidetone`.
- **Gentoo:** `packaging/gentoo/media-sound/realfilter/realfilter-0.3.2.ebuild` and its `metadata.xml` provide the ebuild and upstream metadata.
- **openSUSE and Void:** This repository includes no dedicated recipes for them.
  The Fedora spec is a starting point for RPM-family adaptation.
  openSUSE needs its own `BuildRequires` and macro names.
  Do not add openSUSE or Void files here without an explicit scope change.

## Upstream install contract

### Configure and build

- Configure with Clang 23 for C and C++, LLD 23 (`CMAKE_LINKER_TYPE=LLD`), and LLVM 23 `llvm-ar`/`llvm-ranlib`.
  CMake rejects other compiler, linker, or archive tool versions.
- Use CMake 3.31+, PipeWire 1.6+ development headers (`libpipewire-0.3>=1.6` and `libspa-0.2`), and x86_64.
  CMake also requires pkg-config modules `fftw3f`, `lv2`, and `sndfile`, plus the `fftw3f_threads` library.
- All recipes target x86_64 and configure `CMAKE_BUILD_TYPE=Release`.
  Upstream applies ThinLTO, CFI, and `_FORTIFY_SOURCE=3` only when `CMAKE_BUILD_TYPE=Release`.
  CET hardening applies to every build configuration.
- All recipes pass `-DRF_NATIVE_ARCH=OFF` so packages are portable across x86_64 CPUs.
  Arch also sets `CMAKE_C_FLAGS_RELEASE` and `CMAKE_CXX_FLAGS_RELEASE` to `-DNDEBUG`.
  This keeps Arch's `-O2` flags for its portable Release build.

### Installed files

CMake installs:

- The SPA plugin `libspa-aec-realfilter.so` to `${RF_SPA_PLUGIN_DIR}`.
  The default is the `libspa-0.2` pkg-config `plugindir` plus `/aec`.
  Recipes override this path when the distribution layout differs.
  Debian uses `/usr/lib/$(DEB_HOST_MULTIARCH)/spa-0.2/aec`.
- The LV2 bundle `realfilter_ns.lv2/` to `${RF_LV2_DIR}`.
  The bundle contains `realfilter_ns.so`, `manifest.ttl`, and `realfilter_ns.ttl`.
  Recipes set this under `libdir/lv2`.
  Debian uses `/usr/lib/lv2` and Fedora uses `%{_libdir}/lv2`.
- `realfilter-process` and `realfilter-sidetone` to `${CMAKE_INSTALL_BINDIR}`.
  CMake installs `scripts/sidetone.sh` as `realfilter-sidetone`, and Alpine removes it.
- The systemd user unit `realfilter-sidetone.service` to `${RF_SYSTEMD_USER_UNIT_DIR}`.
  The default is `lib/systemd/user`.
- The PipeWire drop-in `60-realfilter.conf` to `${CMAKE_INSTALL_DATADIR}/pipewire/pipewire.conf.d`.
  Packages that install under `/usr` place it at `/usr/share/pipewire/pipewire.conf.d/60-realfilter.conf`, where PipeWire loads it for every user.
- `README.md` and `LICENSE` to `${CMAKE_INSTALL_DOCDIR}`.
  Arch and Fedora relocate `LICENSE` to their license directories.
- When `RF_GUI_BINARY` names a prebuilt `realfilter-gui` binary, CMake installs it to `${CMAKE_INSTALL_BINDIR}`, its desktop entry `io.github.gotenksIN.realfilter.desktop` to `${CMAKE_INSTALL_DATADIR}/applications`, and its icon `io.github.gotenksIN.realfilter.svg` to `${CMAKE_INSTALL_DATADIR}/icons/hicolor/scalable/apps`.
  CMake does not build the GUI: it is a Rust crate in `gui/` that pins its own toolchain.

### Settings window

- The release workflow builds `realfilter-gui` once per C library with the toolchain in `gui/rust-toolchain.toml` and attaches both binaries to the release:
  `realfilter-gui-<version>-x86_64-linux-gnu` for Arch, Debian, Ubuntu, Fedora, and Gentoo, and `realfilter-gui-<version>-x86_64-linux-musl` for Alpine.
  It builds the glibc binary on Ubuntu 26.04, the oldest glibc among those distributions.
- Each recipe downloads its binary as a second source and passes it to CMake as `RF_GUI_BINARY`.
  The release workflow hands the recipes its fresh build directly, because the assets upload after the packages build.
- The binary loads `libwayland-client`, `libxkbcommon`, and for X11 sessions `libxcb` and `libxkbcommon-x11`, with `dlopen`, and Vulkan when present.
  Package tools cannot detect these, so each recipe lists them as runtime dependencies.
  Without a Vulkan driver, the window draws on the CPU.
- NixOS builds the GUI from source in `packaging/nix/gui.nix`, because a tagged flake cannot pin the hash of a binary built after the tag.
  nixpkgs provides the pinned Rust version.
  Update `cargoHash` whenever `gui/Cargo.lock` changes.

### Activation and sidetone

- On Arch, Debian, Ubuntu, Fedora, Alpine, and Gentoo, the package activates RealFilter through its drop-in in `/usr/share/pipewire/pipewire.conf.d/`.
  PipeWire loads it at its next start, so users log out and back in, or restart their user PipeWire services.
  No package restarts PipeWire, because that would cut the audio of every logged-in user.
- The NixOS module generates the same drop-in in `/etc/pipewire/pipewire.conf.d/` only when `services.realfilter.enable` is true.
- `realfilter-gui` saves settings to a user copy in `~/.config/pipewire/pipewire.conf.d/`.
  The copy sets the `realfilter.config` context property to `user`, and each drop-in loads its module only when that property names it, so PipeWire never loads RealFilter twice.
- On Arch, Debian, Ubuntu, Fedora, and Gentoo, the packaged systemd user unit stays disabled until the user runs `realfilter-sidetone on`.
  On NixOS, set `services.realfilter.sidetone.enable = true` instead.
  On Alpine, use the one-off `pw-loopback -C realfilter_source` command because the package omits the sidetone unit and wrapper.

## Source and release status

- The repository has no git tag and no GitHub release.
- Packaging, license, and install changes in the working tree are not committed yet.
  Commit all source, license, configuration, and install changes, push `main`, and push tag `v0.3.2`.
  GitHub then serves the tag archive as `realfilter-0.3.2.tar.gz`.
  Tagged recipes need that tag before they build.
- **Arch:** The `realfilter` PKGBUILD downloads the `v0.3.2` tag archive and the `realfilter-gui` release binary, and checks their SHA-256 checksums.
  The committed recipe holds `SKIP` for the GUI binary, which does not exist before its release.
  The release workflow sets `pkgver` and `sha256sums` from the release tag archive and the binary it builds, regenerates `.SRCINFO`, and pushes both to the AUR.
- **Arch (`realfilter-bin`):** The PKGBUILD downloads the `realfilter-<version>-<pkgrel>-x86_64.pkg.tar.zst` release asset.
  The committed recipe holds `SKIP`; the release workflow sets `pkgver`, `_srcrel`, and the checksum from the Arch package it builds.
- **Fedora:** `Source0` points to `https://github.com/gotenksIN/realfilter/archive/v%{version}/realfilter-%{version}.tar.gz`.
  Tag `v0.3.2` must exist so GitHub serves its `realfilter-0.3.2.tar.gz` archive.
- **Alpine:** `source` points to `https://github.com/gotenksIN/realfilter/archive/refs/tags/v$pkgver.tar.gz`.
  `sha512sums=""` is intentionally empty until tag `v0.3.2` exists.
  Run `abuild checksum` in `packaging/alpine` after tagging to fill it from the real archive.
- **Gentoo:** `SRC_URI` fetches the `v${PV}` tag archive as `${P}.tar.gz`.
  The package directory intentionally has no `Manifest`.
  `packaging/gentoo/` is not an ebuild repository; copy `packaging/gentoo/media-sound/realfilter` into an existing local overlay before generating metadata or building.
  After tagging, run `pkgdev manifest` or `ebuild realfilter-0.3.2.ebuild manifest` in that package directory to generate the `Manifest`.
- **Debian:** `debian/changelog` uses release version `0.3.2-1`, and no `debian/watch` exists.
  A source package build needs a clean upstream orig tarball without `debian/` or `build/` once the changes are committed.
- **Nix:** `flake.nix` sets `src = self`, so no source hash is pinned.
  No `flake.lock` is committed; run `nix flake lock` on Linux if you want a pinned nixpkgs input.
- When creating the release, update snapshot versions, watch metadata, checksums, and Manifests from the real tag archive.
  Never fake checksums or Manifests.

## Release workflow

`.github/workflows/build-release-packages.yml` builds x86_64 packages for Arch, Debian unstable/testing, Ubuntu 26.04, Fedora 45, Alpine edge, and NixOS when a GitHub release is published.
You can also run it manually with `workflow_dispatch` and an existing release tag such as `v0.3.2`.
The tag must match the project version in `CMakeLists.txt`, and `gui/Cargo.toml` must carry the same version.
The workflow creates a source archive from the tag, builds the `realfilter-gui` binaries with `.github/scripts/build-gui.sh`, runs each distribution build in a container through `.github/scripts/build-*.sh`, uploads the package artifacts, and attaches them and the GUI binaries to that release with `gh release upload`.
After it attaches the assets, it pushes the `PKGBUILD` and `.SRCINFO` of the `realfilter` and `realfilter-bin` AUR packages.
The Arch build job builds `realfilter-bin` from the Arch package it just built, and takes its checksum from that file.
The `publish-aur` job authenticates with the `AUR_SSH_PRIVATE_KEY` repository secret, an SSH private key whose public key is registered on an AUR account that maintains both packages.
It makes no AUR commit when the AUR already has the same files.
Set the `dry_run` input of a manual run to build everything without uploading release assets or changing the AUR; the AUR job then checks that the key's AUR account maintains each package and runs `git push --dry-run`.
It does not create tags or releases or submit packages to other distribution repositories.
Gentoo packaging remains a manual recipe until its build is covered by the workflow.

## Distribution support matrix

The status and version data below reflect release contents as of 2026-12-16.
In this table, "Ready" means the release provides the required toolchain and libraries, not that a package build has passed.
See Validation status for the checks that ran.

| Distribution | Release | Status | Toolchain and notes |
| --- | --- | --- | --- |
| Arch | current | Ready | Clang 23.1.7, CMake 4.5.1, PipeWire 1.6.12. |
| Debian | testing/unstable | Ready | clang-23 23.1.7, CMake 4.4.5, PipeWire 1.6.12. |
| Debian | 13 | Not supported | Lacks LLVM 23. |
| Ubuntu | 26.04 LTS (resolute) | Needs apt.llvm.org on the builder | Archive lacks Clang 23; install `clang-23`, `lld-23`, and `llvm-23` from apt.llvm.org suite `llvm-toolchain-resolute-23`. Launchpad PPAs cannot resolve apt.llvm.org; see `packaging/ubuntu/README.md`. |
| Ubuntu | 26.10 (stonking) | Blocked | Archive has Clang 22 and no Clang 23, and apt.llvm.org has no 26.10 suite. |
| Ubuntu | 27.04 dev (tenacious) | Ready | Archive provides `clang-23`. |
| Fedora | 45 | Ready | clang 23.1.6, CMake 4.3.0, PipeWire 1.6.12. |
| Fedora | 44 | Not supported | Lacks LLVM 23. |
| Alpine | edge | Ready | clang23 23.1.7, CMake 4.5.1, PipeWire 1.6.12. |
| NixOS | unstable | Ready with explicit compiler selection | nixpkgs supplies `llvmPackages_23` and `pipewire`; the default compiler is older, so `package.nix` selects `llvmPackages_23` explicitly. |
| Gentoo | `~amd64` | Ready with unmask | The package, Clang, LLVM, and LLD 23 are `~amd64` and need unmasking; CMake 4.5.1 is `~amd64` or stable CMake 4.3.6; PipeWire 1.6.12 is stable. |

RHEL 10 status is unconfirmed; recheck LLVM 23 and PipeWire 1.6 availability before adapting the Fedora spec.

## Build and check commands

Run these commands in a Linux x86_64 environment after you meet the tag and release prerequisites.

- **Arch:** In `packaging/arch`, run `makepkg -si`.
  Check the package with `namcap realfilter-*.pkg.tar.zst`.
- **Debian and Ubuntu:** Prepare a source tree containing `debian/`.
  Run `dpkg-buildpackage -us -uc -b`, then `lintian ../realfilter_*.changes`.
  On Ubuntu 26.04, add apt.llvm.org `llvm-toolchain-resolute-23` to the builder first.
  Ubuntu 26.10 is blocked, and Ubuntu 27.04 development has `clang-23` in the archive.
- **Fedora:** Build the spec on Fedora 45+ with `fedpkg --release f45 local` in a dist-git checkout, or with `mock` or COPR.
  Then check with `rpmlint` and `fedpkg --release f45 lint`.
- **Alpine:** In `packaging/alpine`, run `abuild checksum && abuild -r` after tag `v0.3.2` exists.
- **Nix:** On x86_64-linux, run `nix flake check --no-build`, then `nix build .#realfilter`.
  Run `nix flake lock` first if you pin nixpkgs.
- **Gentoo:** Copy `packaging/gentoo/media-sound/realfilter` into an existing local overlay, then run `pkgdev manifest` there after tagging.
  Unmask the package and the `~amd64` Clang, LLVM, and LLD 23 packages.
  Run `emerge --ask media-sound/realfilter` and `pkgcheck scan`.

## Validation status

The release workflow's x86_64 Docker build scripts were run locally for Debian unstable, Ubuntu 26.04, Fedora 45, Alpine edge, and NixOS, and the Arch recipe was built with the same `makepkg` steps.
The workflow YAML passes `actionlint`.
Static checks completed: bash and dash syntax checks, ShellCheck, Python `rpm-spec` parsing of the Fedora spec, Deb822 parsing and a `debian/rules` make dry-run, Nix parse/eval and `nix flake check --no-build`, `xmllint` on Gentoo `metadata.xml`, and `git diff --check`.
PipeWire plugin load, LV2 plugin load, and runtime audio tests still need a real Linux x86_64 desktop session.

## Release and validation steps

1. Commit all source, license, configuration, and install changes.
   Push `main` and tag `v0.3.2`.
   Confirm GitHub serves the tag archive as `realfilter-0.3.2.tar.gz`.
2. Update release metadata from the real tag archive.
   Add a `debian/changelog` entry for the release version, and add `debian/watch` if wanted.
   Run `abuild checksum` for Alpine.
   Copy the Gentoo package into a local overlay and run `pkgdev manifest` or `ebuild realfilter-0.3.2.ebuild manifest`.
3. Build every recipe in a clean Linux x86_64 environment: Arch container, Debian/Ubuntu sbuild or pbuilder, Fedora 45 `mock`/COPR, Alpine edge chroot/container, NixOS x86_64-linux builder, or Gentoo `~amd64` environment.
   Resolve build failures before release.
4. Run the upstream verification commands from `AGENTS.md` on Linux instead of adding a test suite.
   Confirm the clean Release build has zero warnings.
   Confirm `nm -D --defined-only build/libspa-aec-realfilter.so` lists only `spa_handle_factory_enum` and `spa_log_topic_enum`.
   Confirm `nm -D --defined-only build/realfilter_ns.lv2/realfilter_ns.so` lists only `lv2_descriptor`.
   On `build/libspa-aec-realfilter.so`, `build/realfilter_ns.lv2/realfilter_ns.so`, and `build/realfilter-process`, confirm `readelf -n` reports `x86 feature: IBT, SHSTK`.
   Confirm `readelf -d` reports `BIND_NOW`.
   Confirm `readelf -lW` reports `GNU_RELRO` and a non-executable `GNU_STACK`.
   Run `./build/realfilter-process` with no arguments and confirm it prints usage and exits with code 1.
5. On a dedicated Linux x86_64 test host or CI runner with PipeWire 1.6+ and an LV2 host, smoke-test runtime behavior.
   Verify the packaged SPA plugin loads in PipeWire and the LV2 bundle loads in an LV2 host.
   Use `realfilter-process` on WAV inputs where test files are available.
   Confirm the packaged config stays inactive until the user copies it.
   Confirm sidetone starts disabled and responds to `realfilter-sidetone on` and `off`.
   On Alpine, confirm the unit and wrapper are absent instead.
6. Record Linux build and package-check results in CI or release notes.
   Real distro builds then supersede the static-only validation in this directory.
