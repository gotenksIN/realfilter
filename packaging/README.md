# Packaging

This tree holds downstream packaging recipes for `realtek-mic-effects`.
Use the recipe for your distribution.
Keep its build and install rules aligned with `CMakeLists.txt`.

## Maintainer

Use `Omkar Chandorkar <gotenksIN@aospa.co>` as the package maintainer in every recipe.
Git history supplies this identity, and `LICENSE` confirms the name.
The recipes use it in `debian/control`, `debian/changelog`, the Arch and Alpine `Maintainer` headers, the Fedora `%changelog`, Gentoo `metadata.xml`, and the Nix `meta.maintainers` entry.

## Included recipes

- **Arch:** `packaging/arch/PKGBUILD` is a VCS package named `realtek-mic-effects-git`.
  It tracks `git+https://github.com/gotenksIN/realfilter.git`.
  Its `pkgver()` runs `git describe --long --tags` and falls back to the commit count and short hash.
- **Debian and Ubuntu:** The shared top-level `debian/` tree targets Debian unstable/testing.
  Ubuntu uses the same tree.
  Read `packaging/ubuntu/README.md` before building for an Ubuntu series.
- **Fedora 45+:** `packaging/fedora/realtek-mic-effects.spec` builds the x86_64 RPM from the tagged source archive.
  It uses the systemd RPM macros.
- **Alpine edge:** `packaging/alpine/APKBUILD` builds the core package with `clang23`, `lld23`, and `llvm23`.
  Alpine uses OpenRC, so the package removes the systemd user unit and the `realtek-mic-sidetone` wrapper.
  A one-off `pw-loopback -C realtek_mic_effects_source` command still works for live monitoring.
- **NixOS:** `flake.nix` exposes the package, an overlay, and `nixosModules.default`.
  The flake uses `packaging/nix/package.nix` and `packaging/nix/module.nix`.
  The module enables nothing by default.
  Opt in to the effects with `services.realtek-mic-effects.enable = true`.
  Opt in to sidetone with `services.realtek-mic-effects.sidetone.enable = true` instead of running `realtek-mic-sidetone`.
- **Gentoo:** `packaging/gentoo/media-sound/realtek-mic-effects/realtek-mic-effects-0.1.0.ebuild` and its `metadata.xml` provide the ebuild and upstream metadata.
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
- All recipes pass `-DRMIC_NATIVE_ARCH=OFF` so packages are portable across x86_64 CPUs.
  Arch also sets `CMAKE_C_FLAGS_RELEASE` and `CMAKE_CXX_FLAGS_RELEASE` to `-DNDEBUG`.
  This keeps Arch's `-O2` flags for its portable Release build.

### Installed files

CMake installs:

- The SPA plugin `libspa-aec-realtek.so` to `${RMIC_SPA_PLUGIN_DIR}`.
  The default is the `libspa-0.2` pkg-config `plugindir` plus `/aec`.
  Recipes override this path when the distribution layout differs.
  Debian uses `/usr/lib/$(DEB_HOST_MULTIARCH)/spa-0.2/aec`.
- The LV2 bundle `rmic_ns.lv2/` to `${RMIC_LV2_DIR}`.
  The bundle contains `rmic_ns.so`, `manifest.ttl`, and `rmic_ns.ttl`.
  Recipes set this under `libdir/lv2`.
  Debian uses `/usr/lib/lv2` and Fedora uses `%{_libdir}/lv2`.
- `rmic-process` and `realtek-mic-sidetone` to `${CMAKE_INSTALL_BINDIR}`.
  CMake installs `scripts/sidetone.sh` as `realtek-mic-sidetone`, and Alpine removes it.
- The systemd user unit `realtek-mic-sidetone.service` to `${RMIC_SYSTEMD_USER_UNIT_DIR}`.
  The default is `lib/systemd/user`.
- The example config `60-realtek-mic-effects.conf` to `${CMAKE_INSTALL_DATADIR}/realtek-mic-effects`.
  Packages that install under `/usr` place it at `/usr/share/realtek-mic-effects/60-realtek-mic-effects.conf`.
- `README.md` and `LICENSE` to `${CMAKE_INSTALL_DOCDIR}`.
  Arch and Fedora relocate `LICENSE` to their license directories.

### Activation and sidetone

- No package activates a drop-in at `~/.config/pipewire/pipewire.conf.d/60-realtek-mic-effects.conf` or `/usr/share/pipewire/pipewire.conf.d/`.
  The NixOS module generates its PipeWire drop-in only when `services.realtek-mic-effects.enable` is true.
- On Arch, Debian, Ubuntu, Fedora, and Gentoo, copy the example and restart your user PipeWire services:

  ```bash
  CONFIG_HOME="${XDG_CONFIG_HOME:-$HOME/.config}"
  install -Dm644 /usr/share/realtek-mic-effects/60-realtek-mic-effects.conf \
      "${CONFIG_HOME}/pipewire/pipewire.conf.d/60-realtek-mic-effects.conf"
  systemctl --user restart pipewire pipewire-pulse
  ```

  On Alpine, copy the same example and restart PipeWire through OpenRC user services instead.
- On Arch, Debian, Ubuntu, Fedora, and Gentoo, the packaged systemd user unit stays disabled until the user runs `realtek-mic-sidetone on`.
  On NixOS, set `services.realtek-mic-effects.sidetone.enable = true` instead.
  On Alpine, use the one-off `pw-loopback -C realtek_mic_effects_source` command because the package omits the sidetone unit and wrapper.

## Source and release status

- The repository has no git tag and no GitHub release.
- Packaging, license, and install changes in the working tree are not committed yet.
  Commit all source, license, configuration, and install changes, push `main`, and push tag `v0.1.0`.
  GitHub then serves the tag archive as `realfilter-0.1.0.tar.gz`.
  Tagged recipes need that tag before they build.
- **Arch:** The PKGBUILD is a VCS `-git` package, so `makepkg` needs the changes committed and pushed.
  It uses `sha256sums=('SKIP')` and recalculates `pkgver` from the fetched git checkout.
  The checked-in `pkgver=r8.e4bf8bc` is only a starting value.
- **Fedora:** `Source0` points to `https://github.com/gotenksIN/realfilter/archive/v%{version}/realfilter-%{version}.tar.gz`.
  Tag `v0.1.0` must exist so GitHub serves its `realfilter-0.1.0.tar.gz` archive.
- **Alpine:** `source` points to `https://github.com/gotenksIN/realfilter/archive/refs/tags/v$pkgver.tar.gz`.
  `sha512sums=""` is intentionally empty until tag `v0.1.0` exists.
  Run `abuild checksum` in `packaging/alpine` after tagging to fill it from the real archive.
- **Gentoo:** `SRC_URI` fetches the `v${PV}` tag archive as `${P}.tar.gz`.
  The package directory intentionally has no `Manifest`.
  `packaging/gentoo/` is not an ebuild repository; copy `packaging/gentoo/media-sound/realtek-mic-effects` into an existing local overlay before generating metadata or building.
  After tagging, run `pkgdev manifest` or `ebuild realtek-mic-effects-0.1.0.ebuild manifest` in that package directory to generate the `Manifest`.
- **Debian:** `debian/changelog` uses snapshot version `0.1.0~git20261216-1`, and no `debian/watch` exists.
  A source package build needs a clean upstream orig tarball without `debian/` or `build/` once the changes are committed.
- **Nix:** `flake.nix` sets `src = self`, so no source hash is pinned.
  No `flake.lock` is committed; run `nix flake lock` on Linux if you want a pinned nixpkgs input.
- When creating the release, update snapshot versions, watch metadata, checksums, and Manifests from the real tag archive.
  Never fake checksums or Manifests.

## Release workflow

`.github/workflows/build-release-packages.yml` builds x86_64 packages for Arch, Debian unstable/testing, Ubuntu 26.04, Fedora 45, Alpine edge, and NixOS when a GitHub release is published.
You can also run it manually with `workflow_dispatch` and an existing release tag such as `v0.1.0`.
The tag must match the project version in `CMakeLists.txt`.
The workflow creates a source archive from the tag, runs each distribution build in a container through `.github/scripts/build-*.sh`, uploads the package artifacts, and attaches them to that release with `gh release upload`.
It does not create tags or releases or submit packages to distribution repositories.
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
  Check the package with `namcap realtek-mic-effects-git-*.pkg.tar.zst`.
- **Debian and Ubuntu:** Prepare a source tree containing `debian/`.
  Run `dpkg-buildpackage -us -uc -b`, then `lintian ../realtek-mic-effects_*.changes`.
  On Ubuntu 26.04, add apt.llvm.org `llvm-toolchain-resolute-23` to the builder first.
  Ubuntu 26.10 is blocked, and Ubuntu 27.04 development has `clang-23` in the archive.
- **Fedora:** Build the spec on Fedora 45+ with `fedpkg --release f45 local` in a dist-git checkout, or with `mock` or COPR.
  Then check with `rpmlint` and `fedpkg --release f45 lint`.
- **Alpine:** In `packaging/alpine`, run `abuild checksum && abuild -r` after tag `v0.1.0` exists.
- **Nix:** On x86_64-linux, run `nix flake check --no-build`, then `nix build .#realtek-mic-effects`.
  Run `nix flake lock` first if you pin nixpkgs.
- **Gentoo:** Copy `packaging/gentoo/media-sound/realtek-mic-effects` into an existing local overlay, then run `pkgdev manifest` there after tagging.
  Unmask the package and the `~amd64` Clang, LLVM, and LLD 23 packages.
  Run `emerge --ask media-sound/realtek-mic-effects` and `pkgcheck scan`.

## Validation status

The release workflow's x86_64 Docker build scripts were run locally for Debian unstable, Ubuntu 26.04, Fedora 45, Alpine edge, and NixOS, and the Arch recipe was built with the same `makepkg` steps.
The workflow YAML passes `actionlint`.
Static checks completed: bash and dash syntax checks, ShellCheck, Python `rpm-spec` parsing of the Fedora spec, Deb822 parsing and a `debian/rules` make dry-run, Nix parse/eval and `nix flake check --no-build`, `xmllint` on Gentoo `metadata.xml`, and `git diff --check`.
PipeWire plugin load, LV2 plugin load, and runtime audio tests still need a real Linux x86_64 desktop session.

## Release and validation steps

1. Commit all source, license, configuration, and install changes.
   Push `main` and tag `v0.1.0`.
   Confirm GitHub serves the tag archive as `realfilter-0.1.0.tar.gz`.
2. Update release metadata from the real tag archive.
   Move `debian/changelog` from snapshot `0.1.0~git20261216-1` to the release version as appropriate, and add `debian/watch` if wanted.
   Run `abuild checksum` for Alpine.
   Copy the Gentoo package into a local overlay and run `pkgdev manifest` or `ebuild realtek-mic-effects-0.1.0.ebuild manifest`.
   Confirm Arch `pkgver()` from the pushed repository, and refresh the checked-in `pkgver` if desired.
3. Build every recipe in a clean Linux x86_64 environment: Arch container, Debian/Ubuntu sbuild or pbuilder, Fedora 45 `mock`/COPR, Alpine edge chroot/container, NixOS x86_64-linux builder, or Gentoo `~amd64` environment.
   Resolve build failures before release.
4. Run the upstream verification commands from `AGENTS.md` on Linux instead of adding a test suite.
   Confirm the clean Release build has zero warnings.
   Confirm `nm -D --defined-only build/libspa-aec-realtek.so` lists only `spa_handle_factory_enum` and `spa_log_topic_enum`.
   Confirm `nm -D --defined-only build/rmic_ns.lv2/rmic_ns.so` lists only `lv2_descriptor`.
   On `build/libspa-aec-realtek.so`, `build/rmic_ns.lv2/rmic_ns.so`, and `build/rmic-process`, confirm `readelf -n` reports `x86 feature: IBT, SHSTK`.
   Confirm `readelf -d` reports `BIND_NOW`.
   Confirm `readelf -lW` reports `GNU_RELRO` and a non-executable `GNU_STACK`.
   Run `./build/rmic-process` with no arguments and confirm it prints usage and exits with code 1.
5. On a dedicated Linux x86_64 test host or CI runner with PipeWire 1.6+ and an LV2 host, smoke-test runtime behavior.
   Verify the packaged SPA plugin loads in PipeWire and the LV2 bundle loads in an LV2 host.
   Use `rmic-process` on WAV inputs where test files are available.
   Confirm the packaged config stays inactive until the user copies it.
   Confirm sidetone starts disabled and responds to `realtek-mic-sidetone on` and `off`.
   On Alpine, confirm the unit and wrapper are absent instead.
6. Record Linux build and package-check results in CI or release notes.
   Real distro builds then supersede the static-only validation in this directory.
