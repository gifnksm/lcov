# Changelog

All notable changes to lcov-util will be documented in this file.

The format is based on [Keep a Changelog], and this project adheres to
[Semantic Versioning].

[Keep a Changelog]: https://keepachangelog.com/en/1.1.0/
[Semantic Versioning]: https://semver.org/spec/v2.0.0.html

<!-- next-header -->

## [Unreleased] - ReleaseDate

### Added

* Add the `--loose` option to `lcov-filter`.
* Read and preserve LCOV 2.2+ `FNL`/`FNA` function coverage in `lcov-merge` and
  `lcov-filter`. ([#266])

### Changed

* When reading tracefiles, `lcov-merge` and `lcov-filter` now reject conflicting
  function start lines and line checksums for the same test and source file.
  Use `--loose` with either command to accept these conflicts within and between
  tracefiles.

### Fixed

* Preserve coverage from repeated sections for the same test and source file in
  `lcov-merge` and `lcov-filter`. ([#264])
* Add execution counts from repeated `DA` and `BRDA` records within a section in
  both commands.
* Preserve function execution counts in `lcov-merge` and `lcov-filter` when an
  `FN` record follows `FNDA` records for the same function. ([#265])

## [0.2.3] - 2026-12-31

### Added

* Build precompiled CLI archives with shell completions and man pages for GitHub Releases.

### Changed

* Run the template CI and use crates.io Trusted Publishing for releases.
* Rename the default branch from `master` to `main` and update the coverage
  badges and release instructions.

### Fixed

* Accept LCOV tracefiles containing blank or whitespace-only lines in
  `lcov-merge` and `lcov-filter` while preserving the original line numbers
  in parse errors (via the [lcov parser fix][#246]).
* Cap line and branch execution counts at `u64::MAX` when `lcov-merge` or
  `lcov-filter` merges tracefiles. ([#247])
* Cap function execution counts at `u64::MAX` when either command reads
  multiple `FNDA` records for the same function within a tracefile section.
* Cap function, branch, and line coverage totals and hit counts at `u32::MAX`
  when `lcov-merge` or `lcov-filter` writes a report.

### Removed

* Remove the unmaintained Arch Linux PKGBUILD and RPM packaging files.

## [0.2.2] - 2026-03-22

### Added

* Add `lcov-filter` with `--remap-path-prefix` and `--remap-path-regex` for
  rewriting source paths. Regex replacements accept both Rust and Python
  capture group syntax.

### Changed

* Raise the minimum supported Rust version from 1.56.1 to 1.85.0 (matching
  [lcov 0.8.2]).

## [0.2.1] - 2022-07-18

### Changed

* Mark the crate as passively maintained in its package metadata.

## [0.2.0] - 2022-07-18

### Changed

* Declare Rust 1.56.1 as the minimum supported Rust version (matching
  [lcov 0.8.0], now pinned in `Cargo.lock`).

## [0.1.9] - 2022-06-26

### Changed

* Add a test that checks the Arch Linux PKGBUILD version against Cargo.toml.

## [0.1.8] - 2022-06-26

### Changed

* Version-only release. Update the crate and Arch Linux package to 0.1.8.

## [0.1.7] - 2022-06-26

### Changed

* Move CI and release automation from Travis CI to GitHub Actions.

## [0.1.6] - 2021-09-26

### Added

* Add a PKGBUILD for building and installing an Arch Linux package.

### Changed

* When `lcov-merge` encounters an unexpected record, report both the actual
  and expected record kinds (improved in [lcov 0.7.0]).

### Fixed

* Accept tracefiles with coverage records in nonstandard order within a
  section (fixed in [lcov 0.7.0]).

## [0.1.5] - 2020-07-29

### Removed

* Stop printing optional backtraces on `lcov-merge` errors (following the
  switch away from `failure` in [lcov 0.6.0]).

## [0.1.4] - 2019-02-18

### Changed

* Build the command-line tools with the Rust 2018 edition (also adopted by
  [lcov 0.5.0], now pinned in `Cargo.lock`).

## [0.1.3] - 2018-05-03

### Changed

* Check `Cargo.lock` into the repository to record dependency versions.

## [0.1.2] - 2018-04-15

### Added

* Add packaging files for building an RPM.

### Fixed

* Use the last of successive `TN:` records before a source file and ignore
  stray `TN:` records at the end of a tracefile (fixed in [lcov 0.4.1]).

## [0.1.1] - 2018-02-13

### Added

* Add `--loose` to merge tracefiles while ignoring conflicts such as checksum
  mismatches (using the lossy merge API introduced in [lcov 0.2.0]).

### Fixed

* Stop treating the executable name as an input path.

## [0.1.0] - 2018-02-09

* Add `lcov-merge` to combine multiple LCOV tracefiles and write the merged
  tracefile to standard output.

<!-- next-url -->
[Unreleased]: https://github.com/gifnksm/lcov/compare/v0.2.3...HEAD
[0.2.3]: https://github.com/gifnksm/lcov/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/gifnksm/lcov/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/gifnksm/lcov/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/gifnksm/lcov/compare/v0.1.9...v0.2.0
[0.1.9]: https://github.com/gifnksm/lcov/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/gifnksm/lcov/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/gifnksm/lcov/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/gifnksm/lcov/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/gifnksm/lcov/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/gifnksm/lcov/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/gifnksm/lcov/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/gifnksm/lcov/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/gifnksm/lcov/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/gifnksm/lcov/commits/v0.1.0

[#246]: https://github.com/gifnksm/lcov/pull/246
[#247]: https://github.com/gifnksm/lcov/issues/247
[#264]: https://github.com/gifnksm/lcov/issues/264
[#265]: https://github.com/gifnksm/lcov/issues/265
[#266]: https://github.com/gifnksm/lcov/issues/266
[lcov 0.8.2]: https://github.com/gifnksm/lcov/compare/lcov-v0.8.1...lcov-v0.8.2
[lcov 0.8.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.7.2...lcov-v0.8.0
[lcov 0.7.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.6.0...lcov-v0.7.0
[lcov 0.6.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.5.0...lcov-v0.6.0
[lcov 0.5.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.4.2...lcov-v0.5.0
[lcov 0.4.1]: https://github.com/gifnksm/lcov/compare/lcov-v0.4.0...lcov-v0.4.1
[lcov 0.2.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.1.2...lcov-v0.2.0
