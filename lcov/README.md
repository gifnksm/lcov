<!-- rumdl-disable MD063 -->
<!-- cargo-sync-rdme title [[ -->
# lcov
<!-- cargo-sync-rdme ]] -->
<!-- rumdl-enable MD063 -->
<!-- cargo-sync-rdme badge [[ -->
[![Maintenance: passively-maintained](https://img.shields.io/badge/maintenance-passively--maintained-yellowgreen.svg?style=flat-square)](https://doc.rust-lang.org/cargo/reference/manifest.html#the-badges-section)
[![crates.io](https://img.shields.io/crates/v/lcov.svg?logo=rust&style=flat-square)](https://crates.io/crates/lcov)
[![docs.rs](https://img.shields.io/docsrs/lcov.svg?logo=docs.rs&style=flat-square)](https://docs.rs/lcov)
[![GitHub Actions: CI](https://img.shields.io/github/actions/workflow/status/gifnksm/lcov/ci.yml.svg?label=CI&logo=github&style=flat-square)](https://github.com/gifnksm/lcov/actions/workflows/ci.yml)
[![GitHub Actions: Audit](https://img.shields.io/github/actions/workflow/status/gifnksm/lcov/audit.yml.svg?label=Audit&logo=github&style=flat-square)](https://github.com/gifnksm/lcov/actions/workflows/audit.yml)
[![Codecov](https://img.shields.io/codecov/c/github/gifnksm/lcov.svg?label=codecov&logo=codecov&style=flat-square)](https://codecov.io/gh/gifnksm/lcov)
<!-- cargo-sync-rdme ]] -->

<!-- cargo-sync-rdme rustdoc [[ -->
LCOV tracefile parser/merger/filter in pure Rust.

[LCOV] is a graphical front-end for coverage testing tool [gcov]. It collects
gcov data for multiple source files and stores them into the file called as
“tracefile”.

The purpose of this crate is to operate the LCOV tracefile faster than
[the original LCOV Perl implementation][LCOV GitHub].

## Performance

See [the README of `lcov-util`][readme-lcov-util].

## Data Structure

In this crate, the data structure corresponding to each line of the LCOV
tracefile is called “LCOV record” and is represented as [`Record`]. Each line of
the LCOV tracefile is composed of a string representing a kind of the record, a
colon, a comma-separated field list:

````lcov
<KIND>:<field#0>,<field#1>,...<field#N>
````

LCOV record kind is represented as a variant of [`Record`] or [`RecordKind`].
Each field of an LCOV record corresponds to a field in a struct-like variant of
[`Record`].

For details of the LCOV tracefile syntax, see
[the manpage of geninfo][geninfo(1)].

## Examples

Parsing an LCOV tracefile:

````rust
use lcov::{Reader, Record, RecordKind};

// Reader yields records or read and parse errors.
let mut reader = Reader::open_file("tests/fixtures/report.info")?;

// Collect the read records into a vector.
let records = reader.collect::<Result<Vec<_>, _>>()?;
assert_eq!(records[0], Record::TestName { name: "".into() });
assert_eq!(records[1].kind(), RecordKind::SourceFile);

// Outputs the read records in LCOV tracefile format.
for record in records {
    println!("{}", record);
}
````

Creating an LCOV report from `String`:

````rust
use lcov::{Reader, Record};

let input = "\
TN:test_name
SF:/path/to/source/file.rs
DA:1,2
DA:3,0
DA:5,6
LF:3
LH:2
end_of_record
";

// `&[u8]` implements `BufRead`, so you can pass it as an argument to `Reader::new`.
let mut reader = Reader::new(input.as_bytes());

let records = reader.collect::<Result<Vec<_>, _>>()?;
assert_eq!(
    records[0],
    Record::TestName {
        name: "test_name".into()
    }
);
assert_eq!(
    records[1],
    Record::SourceFile {
        path: "/path/to/source/file.rs".into()
    }
);

// Creates an `String` in tracefile format. In this example, it is the same as `input`.
let output = records
    .into_iter()
    .map(|rec| format!("{}\n", rec))
    .collect::<String>();
assert_eq!(input, output);
````

Merging tracefiles:

[LCOV]: http://ltp.sourceforge.net/coverage/lcov.php
[gcov]: http://gcc.gnu.org/onlinedocs/gcc/Gcov.html
[LCOV GitHub]: https://github.com/linux-test-project/lcov
[readme-lcov-util]: https://github.com/gifnksm/lcov/blob/main/README.md
[`Record`]: https://docs.rs/lcov/0.8.2/lcov/record/enum.Record.html "enum lcov::record::Record"
[`RecordKind`]: https://docs.rs/lcov/0.8.2/lcov/record/enum.RecordKind.html "enum lcov::record::RecordKind"
[geninfo(1)]: http://ltp.sourceforge.net/coverage/lcov/geninfo.1.php

````rust
use lcov::{Record, RecordKind, Report};

// Creates an empty `Report`.
let mut report = Report::new();

// Merges a first file.
report.merge(Report::from_file("tests/fixtures/report.init.info")?)?;

// Merges a second file.
report.merge(Report::from_file("tests/fixtures/report.run.info")?)?;

// Outputs the merge result in LCOV tracefile format.
for record in report.into_records() {
    println!("{}", record);
}
````
<!-- cargo-sync-rdme ]] -->

## Minimum Supported Rust Version (MSRV)

The minimum supported Rust version is **Rust 1.85.0**. At least the last 3
versions of stable Rust are supported at any given time.

While a crate is pre-release status (0.x.x) it may have its MSRV bumped in a
patch release. Once a crate has reached 1.x, any MSRV bump will be accompanied
with a new minor version.

## License

This project is licensed under either of [Apache License, Version 2.0] or
[MIT license] at your option.

[Apache License, Version 2.0]: ../LICENSE-APACHE
[MIT license]: ../LICENSE-MIT

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.

See [CONTRIBUTING.md].

[CONTRIBUTING.md]: ../CONTRIBUTING.md
