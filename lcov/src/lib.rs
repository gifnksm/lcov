//! LCOV tracefile parser/merger/filter in pure Rust.
//!
//! [LCOV] is a graphical front-end for coverage testing tool [gcov]. It collects
//! gcov data for multiple source files and stores them into the file called as
//! "tracefile".
//!
//! The purpose of this crate is to operate the LCOV tracefile faster than
//! [the original LCOV Perl implementation][LCOV GitHub].
//!
//! # Performance
//!
//! See [the README of `lcov-util`][readme-lcov-util].
//!
//! # Data Structure
//!
//! In this crate, the data structure corresponding to each line of the LCOV
//! tracefile is called "LCOV record" and is represented as [`Record`]. Each line of
//! the LCOV tracefile is composed of a string representing a kind of the record, a
//! colon, a comma-separated field list:
//!
//! ```lcov
//! <KIND>:<field#0>,<field#1>,...<field#N>
//! ```
//!
//! LCOV record kind is represented as a variant of [`Record`] or [`RecordKind`].
//! Each field of an LCOV record corresponds to a field in a struct-like variant of
//! [`Record`].
//!
//! For details of the LCOV tracefile syntax, see
//! [the manpage of geninfo][geninfo(1)].
//!
//! # Examples
//!
//! Read individual records from LCOV text.
//!
//! ```rust
//! use lcov::{Reader, Record};
//!
//! let input = "\
//! SF:foo.c
//! DA:3,2
//! end_of_record
//! ";
//!
//! // Reader yields records or read and parse errors.
//! let reader = Reader::new(input.as_bytes());
//!
//! let records = reader.collect::<Result<Vec<_>, _>>()?;
//! assert_eq!(
//!     records,
//!     [
//!         Record::SourceFile {
//!             path: "foo.c".into()
//!         },
//!         Record::LineData {
//!             line: 3,
//!             count: 2,
//!             checksum: None,
//!         },
//!         Record::EndOfRecord,
//!     ]
//! );
//!
//! // Outputs the read records in LCOV tracefile format.
//! for record in records {
//!     println!("{}", record);
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Parse LCOV text into a report and write it back in tracefile format.
//!
//! ```rust
//! use lcov::Report;
//!
//! let input = "\
//! TN:test_name
//! SF:/path/to/source/file.rs
//! DA:1,2
//! DA:3,0
//! DA:5,6
//! LF:3
//! LH:2
//! end_of_record
//! ";
//!
//! let report = input.parse::<Report>()?;
//!
//! let output = report
//!     .into_records()
//!     .map(|record| format!("{record}\n"))
//!     .collect::<String>();
//! assert_eq!(input, output);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! Merging tracefiles:
//!
//! ```rust
//! use lcov::{Record, RecordKind, Report};
//!
//! // Creates an empty `Report`.
//! let mut report = Report::new();
//!
//! // Merges a first file.
//! report.merge(Report::from_file("tests/fixtures/report.init.info")?)?;
//!
//! // Merges a second file.
//! report.merge(Report::from_file("tests/fixtures/report.run.info")?)?;
//!
//! // Outputs the merge result in LCOV tracefile format.
//! for record in report.into_records() {
//!     println!("{}", record);
//! }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! [LCOV]: http://ltp.sourceforge.net/coverage/lcov.php
//! [gcov]: http://gcc.gnu.org/onlinedocs/gcc/Gcov.html
//! [LCOV GitHub]: https://github.com/linux-test-project/lcov
//! [geninfo(1)]: http://ltp.sourceforge.net/coverage/lcov/geninfo.1.php
//! [readme-lcov-util]: https://github.com/gifnksm/lcov/blob/main/README.md

#![cfg_attr(docsrs, feature(doc_cfg))]

pub use reader::Reader;
pub use record::{Record, RecordKind};
pub use report::Report;

pub mod filter;
pub mod reader;
pub mod record;
pub mod report;
