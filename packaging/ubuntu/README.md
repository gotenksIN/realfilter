# Ubuntu packaging

Ubuntu builds use the shared top-level `debian/` packaging tree.
Do not duplicate that packaging or add PPA configuration, CI, or credentials in this directory.

## Toolchain requirement

`clang-23`, `lld-23`, and `llvm-23` are build-time requirements only.
You do not need apt.llvm.org to install the resulting binary `.deb`.
The package gets its runtime library dependencies from `dpkg-shlibdeps` and depends explicitly on `pipewire (>= 1.6)`.
Do not add Clang 22 compatibility patches; the project requires Clang 23.

## Series status

### Ubuntu 26.04 LTS (resolute)

The archive has PipeWire 1.6.2 and CMake 4.2.3.
It has Clang 22 but no Clang 23, LLD 23, or LLVM 23 packages.
On a 26.04 builder, first install `clang-23`, `lld-23`, and `llvm-23` from apt.llvm.org's `llvm-toolchain-resolute-23` repository.

### Launchpad PPAs

Launchpad resolves PPA build dependencies only from the Ubuntu archive and other Launchpad PPAs, not apt.llvm.org.
A 26.04 PPA build therefore needs LLVM 23 from another Launchpad PPA.
Otherwise, build for 26.04 on a 26.04 system with the apt.llvm.org repository enabled and publish the binary `.deb` separately.

### Ubuntu 26.10 (stonking)

The 26.10 archive has Clang 22, but no Clang 23, LLD 23, or LLVM 23 packages.
apt.llvm.org has no `stonking` suite, so 26.10 needs another source for LLVM 23 or must wait for 27.04.

### Ubuntu 27.04 development (tenacious)

The 27.04 archive has `clang-23` 23.1.5, so the shared `debian/` tree can build there.

## Packaging metadata

Use `Omkar Chandorkar <gotenksIN@aospa.co>` as the maintainer in `debian/control` and `debian/changelog`.
Use the snapshot version `0.1.0~git20261216-1` in `debian/changelog` until an upstream release tag or orig tarball exists.
