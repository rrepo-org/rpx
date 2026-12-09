# Changelog

All notable changes to rpx are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and rpx adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

[Unreleased]: https://github.com/rrepo-org/rpx/compare/v2.2.0...HEAD
[2.2.0]: https://github.com/rrepo-org/rpx/compare/v2.1.1...v2.2.0
[2.1.1]: https://github.com/rrepo-org/rpx/compare/v2.1.0...v2.1.1
[2.1.0]: https://github.com/rrepo-org/rpx/compare/v2.0.1...v2.1.0
[2.0.1]: https://github.com/rrepo-org/rpx/compare/v2.0.0...v2.0.1
[2.0.0]: https://github.com/rrepo-org/rpx/compare/v1.7.0...v2.0.0

## [Unreleased]

## [2.2.0]

### Added

- Install Linux binaries from CRAN-like repositories that use R's `bin/linux/<codename>-<arch>/contrib/<x.y>` layout, for Ubuntu and Debian on x86_64 and aarch64 and any R version. rpx reads the distribution from `/etc/os-release` and falls back to source packages when it is unsupported or no binary is available.
- Request the `Path`/`File` that a binary `PACKAGES` index lists for the locked version, then R's default file name, so binaries of older versions are found when a newer version is current.
- Install bzip2- and zstd-compressed binary archives with `r-package-installer` 0.2.1.

### Changed

- CRAN-like repositories fetch their binary `PACKAGES` index once per sync on every platform.
- Linux binary cache entries are keyed by distribution. Existing Windows and macOS cache entries remain valid.

### Fixed

- Key Linux source-build cache entries by distribution release, so a shared cache no longer reuses packages compiled on another distribution. Existing Linux source-build entries rebuild once.

## [2.1.1]

### Fixed

- Install XZ-compressed macOS R 4.6 binaries, including archives named `.tgz`, by detecting binary archive formats with `r-package-installer` 0.2.

### Changed

- Refresh prepared binary installation cache entries for automatic format detection. Downloaded artifacts remain reusable.

## [2.1.0]

### Added

- Added repeatable `rpx init --with` development-tool selection, testthat starter tests, and roxygen2 package configuration. Testthat setup is available only for R packages.
- Added optional `rpx init --publish` scaffolding for R packages. The generated GitHub Actions workflow publishes a source archive to rrepo and GitHub Releases when a tag matches the package version.
- Added `RPX_DATA_DIR` and `RPX_CACHE_DIR` environment variables to override the project-library and cache locations.

### Changed

- Reuse Git source archives by resolved commit and local source archives by full package-tree content, avoiding repeated `R CMD build` calls. Both use the same prepared-installation cache as registry sources, including resolved dependency versions.
- Show progress while the interactive `rpx init` wizard resolves and installs packages.
- Reorganized the repository into a Cargo workspace. Source installs now use `cargo install --path crates/rpx --locked`, and the Dockerfile is at the repository root.
- Run integration tests with native R processes instead of Docker. Contributors need R on `PATH` and the toolchain required to compile R source packages.

### Fixed

- Resolve previously selected CRAN-like package versions from source archives even when archive directory listings are unavailable.
- Consider every version advertised in a CRAN-like `PACKAGES` index during resolution, including older indexed versions.

## [2.0.1]

### Fixed

- Fixed `rpx sync` rejecting pak 0.11.1 and other source packages with embedded private build paths in debug metadata by updating `r-package-installer` to 0.1.2.

## [2.0.0]

### Breaking changes

- Migrated `rpx.lock` to schema version 5. Existing lockfiles must be regenerated with `rpx lock` before they can be synchronized.
- Removed `--default-repo` and `--no-default-repo` from `add`, `remove`, and `lock`. Projects now always have one persistent base repository, configured with `rpx repo base set` and restored with `rpx repo base reset`.
- Reworked project initialization. `rpx init` now initializes only a new or completely empty target directory and generates an installable package by default.
- Changed the operating-system project directory organization from Scalerail to rrepo. Existing caches and project libraries are not migrated and can be recreated with `rpx sync`.

### Added

- Added Git package repositories from GitHub, GitLab, Bitbucket, and generic Git URLs. Branches and tags are resolved to immutable commits in the lockfile.
- Added persistent base, additional, and Git repository management through `rpx repo`.
- Added `--depends`, `--imports`, `--linking-to`, `--suggests`, and `--dev` dependency field selection to `rpx add`.
- Added version constraints to `rpx add` using forms such as `'digest@>=0.6.37'`.
- Added automatic lower and next-major upper bounds when an unconstrained repository package is added.
- Added `--no-install-project` to `add`, `remove`, and `sync` for synchronizing only package dependencies.
- Added dependency-only projects through `rpx init --type project`.
- Added interactive project type, base repository, development dependency, and Git repository selection to `rpx init`.
- Added cross-platform end-to-end coverage for Linux, macOS, and Windows.

### Changed

- The built-in rrepo-backed CRAN universe is now an explicit base repository that can be replaced per project.
- `rpx init` generates package metadata, namespace, build exclusions, license files, a lockfile, and an isolated project library in one flow.
- Git repository operations use the installed `git` executable and the user's configured credential helpers or SSH agent.
- Package metadata parsing and DESCRIPTION mutations use the shared `r-metadata` implementation.
- Package installation uses library transactions so failed installs do not publish partial package directories.
- Synchronization schedules package operations from the complete hard-dependency graph and reports dependency cycles and missing packages directly.
- `rpx run` validates the locked environment, executes commands without an implicit shell, and reliably propagates command failures.

### Fixed

- Preserved R package installation diagnostics, including failures from packages such as `RcppParallel` on Windows.
- Isolated source package builds from project and repository checkout directories.
- Restored case-insensitive package sorting in `DESCRIPTION`.
- Improved diagnostics for invalid CRAN package indexes and malformed package metadata.
- Removed stale packages and interrupted installation state more reliably during synchronization.
