# Changelog

All notable changes to lcov will be documented in this file.

The format is based on [Keep a Changelog], and this project adheres to
[Semantic Versioning].

[Keep a Changelog]: https://keepachangelog.com/en/1.1.0/
[Semantic Versioning]: https://semver.org/spec/v2.0.0.html

<!-- next-header -->

## [Unreleased] - ReleaseDate

### Added

* Add `ParseOptions` and `MergeOptions` to control how reports handle conflicting
  function start lines, conflicting line checksums, and execution count overflow.
  Use them with `Report::from_reader_with_options`, `Report::from_file_with_options`,
  and `Report::merge_with_options`. The `STRICT` presets return an error on count
  overflow.
* Parse `Report` directly from LCOV text with `FromStr` or
  `Report::from_str_with_options`, or from bytes with `Report::from_bytes` or
  `Report::from_bytes_with_options`.
* Parse and write LCOV 2.2+ `FNL`/`FNA` function leaders and aliases. Reports
  retain optional function end lines and count modern function coverage by group.
  Sections with only legacy function records keep the `FN`/`FNDA` output format.
  ([#266])

### Changed

* **Breaking change.** `Record`, `RecordKind`, `reader::Error`,
  `ParseRecordError`, `report::ParseError`, and `report::MergeError` are now
  non-exhaustive. Matches on these enums outside the crate require a catch-all
  arm.
* **Breaking change.** `Report` and
  `report::section::{Value, branch::Value, function::Value, line::Value}` are now
  non-exhaustive. Outside the crate, construct a report with `Report::new()` or a
  value with `Default::default()`, then set the public fields as needed. Use
  `..` when destructuring these structs.
* **Breaking change.** `ParseRecordKindError` is now a non-exhaustive enum with
  an `UnknownRecordKind { kind }` variant that carries the unrecognized kind.
  The error implements `Display` and `std::error::Error` and no longer implements
  `Copy`.
* **Breaking change.** `Report::from_reader` and `Report::from_file` now reject
  conflicting function start lines and line checksums when combining coverage
  for the same test and source file. To accept these conflicts, pass
  `&ParseOptions::LOOSE` to `Report::from_reader_with_options` or
  `Report::from_file_with_options`.

### Fixed

* Merge sections for the same test and source file when reading a tracefile.
  A test name applies to subsequent sections until another `TN:` record appears.
  ([#264])
* Add execution counts from repeated `DA` and `BRDA` records within a section.
* Preserve function execution counts when an `FN` record follows `FNDA` records
  for the same function within a tracefile section. ([#265])

## [0.8.3] - 2026-12-31

### Fixed

* Skip blank and whitespace-only lines in `Reader` while preserving physical
  line numbers in parse errors. ([#246])
* Cap line and branch execution counts at `u64::MAX` in `Report::merge` and
  `Report::merge_lossy`. ([#247])
* Cap function execution counts at `u64::MAX` when parsing multiple `FNDA`
  records for the same function within a tracefile section.
* Cap function, branch, and line coverage totals and hit counts at `u32::MAX`
  when converting a report to LCOV records with `Report::into_records`.

## [0.8.2] - 2026-03-22

### Changed

* Raise the minimum supported Rust version from 1.56.1 to 1.85.0.

## [0.8.1] - 2022-07-18

### Changed

* Mark the crate as passively maintained in its package metadata.

## [0.8.0] - 2022-07-18

### Changed

* Declare Rust 1.56.1 as the minimum supported Rust version.

## [0.7.2] - 2022-06-26

### Changed

* Remove the obsolete Travis CI badge from the package metadata and clean up
  the release script.

## [0.7.1] - 2022-06-26

### Changed

* Move CI and release automation from Travis CI to GitHub Actions.

## [0.7.0] - 2021-09-26

### Changed

* **Breaking:** `ParseError::UnexpectedRecord` now has named `found` and
  `expected` fields. Its error message identifies both record kinds.

### Fixed

* Accept coverage records that appear out of order within a section. ([#31])

## [0.6.0] - 2020-07-29

### Changed

* **Breaking:** Error types implement `std::error::Error`, and
  `ParseError::Read` contains a typed `reader::Error`. Custom iterators passed
  to `Report::from_reader` must produce errors convertible to `reader::Error`.

## [0.5.0] - 2019-02-18

### Changed

* Migrate the crate to the Rust 2018 edition.

## [0.4.2] - 2018-05-03

### Changed

* Check the workspace's `Cargo.lock` into the repository to record dependency
  versions.

## [0.4.1] - 2018-04-15

### Fixed

* Handle repeated `TN:` records before a source file and ignore stray `TN:`
  records at the end of a tracefile.

## [0.4.0] - 2018-02-18

### Changed

* **Breaking:** Apply a `LineNum` filter to each report section with
  `LineNum::apply` and select ranges with `LineNum::insert(range)`. Callers
  select the filter for each source file.

## [0.3.0] - 2018-02-13

### Added

* Add `Report::from_file` to parse a report directly from a file path.

### Changed

* **Breaking:** Use `Reader::open_file` in place of `lcov::open_file` to read
  records from a file.

## [0.2.0] - 2018-02-12

### Added

* Expose `Report::sections` so callers can inspect and modify coverage data by
  test name and source file.
* Add `Report::merge_lossy` to merge coverage while ignoring conflicts such as
  checksum mismatches.

### Changed

* **Breaking:** Parse inputs with `Report::from_reader` before passing the
  resulting reports to `Report::merge`. Use `Report::into_records` to turn a
  report back into records.

## [0.1.2] - 2018-02-10

### Added

* Add `lcov::open_file` to iterate over a tracefile's records from a file path.

## [0.1.1] - 2018-02-09

### Changed

* Move the library into the `lcov` workspace member so it can be released
  separately from `lcov-util`.

## [0.1.0] - 2018-02-05

* First release with LCOV tracefile parsing, merging, and line filtering.

<!-- next-url -->
[Unreleased]: https://github.com/gifnksm/lcov/compare/lcov-v0.8.3...HEAD
[0.8.3]: https://github.com/gifnksm/lcov/compare/lcov-v0.8.2...lcov-v0.8.3
[0.8.2]: https://github.com/gifnksm/lcov/compare/lcov-v0.8.1...lcov-v0.8.2
[0.8.1]: https://github.com/gifnksm/lcov/compare/lcov-v0.8.0...lcov-v0.8.1
[0.8.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.7.2...lcov-v0.8.0
[0.7.2]: https://github.com/gifnksm/lcov/compare/lcov-v0.7.1...lcov-v0.7.2
[0.7.1]: https://github.com/gifnksm/lcov/compare/lcov-v0.7.0...lcov-v0.7.1
[0.7.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.6.0...lcov-v0.7.0
[0.6.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.5.0...lcov-v0.6.0
[0.5.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.4.2...lcov-v0.5.0
[0.4.2]: https://github.com/gifnksm/lcov/compare/lcov-v0.4.1...lcov-v0.4.2
[0.4.1]: https://github.com/gifnksm/lcov/compare/lcov-v0.4.0...lcov-v0.4.1
[0.4.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.3.0...lcov-v0.4.0
[0.3.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.2.0...lcov-v0.3.0
[0.2.0]: https://github.com/gifnksm/lcov/compare/lcov-v0.1.2...lcov-v0.2.0
[0.1.2]: https://github.com/gifnksm/lcov/compare/lcov-v0.1.1...lcov-v0.1.2
[0.1.1]: https://github.com/gifnksm/lcov/compare/lcov-v0.1.0...lcov-v0.1.1
[0.1.0]: https://github.com/gifnksm/lcov/commits/lcov-v0.1.0

[#246]: https://github.com/gifnksm/lcov/pull/246
[#247]: https://github.com/gifnksm/lcov/issues/247
[#264]: https://github.com/gifnksm/lcov/issues/264
[#265]: https://github.com/gifnksm/lcov/issues/265
[#266]: https://github.com/gifnksm/lcov/issues/266
[#31]: https://github.com/gifnksm/lcov/issues/31
