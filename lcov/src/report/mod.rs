//! A coverage report.
//!
//! The [`Report`] structure contains coverage information of every file.
//!
//! [`Report`]: struct.Report.html
use std::{
    collections::{BTreeMap, btree_map::Entry},
    fmt,
    path::Path,
    str::FromStr,
};

pub use self::{
    error::{MergeError, ParseError},
    options::{MergeOptions, ParseOptions},
};
use self::{parser::Parser, section::Sections};
use super::{Reader, Record, RecordKind, reader::Error as ReadError};

#[macro_use]
mod parser;
mod error;
mod helper;
mod options;
pub mod section;
#[cfg(test)]
mod tests;

/// An accumulated coverage information from some LCOV tracefiles.
///
/// `Report` is used for merging/filtering the coverage information.
///
/// # Examples
///
/// Merges LCOV tracefiles and outputs the result in LCOV tracefile format:
///
/// ```rust
/// use lcov::Report;
///
/// let mut report = Report::new();
///
/// // Merges a first file.
/// report.merge(Report::from_file("tests/fixtures/report.init.info")?)?;
///
/// // Merges a second file.
/// report.merge(Report::from_file("tests/fixtures/report.run.info")?)?;
///
/// // Outputs the merge result in LCOV tracefile format.
/// for record in report.into_records() {
///     println!("{}", record);
/// }
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct Report {
    /// Coverage information about every source files.
    pub sections: Sections,
}

impl Report {
    /// Creates an empty report.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::Report;
    /// let report = Report::new();
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reads LCOV records into a report using the given options.
    ///
    /// Sections with the same test name and source file are merged using
    /// [`ParseOptions::merge_options`].
    ///
    /// # Errors
    ///
    /// Returns a [`ParseError`] if reading or parsing fails, or if the merge options
    /// reject a conflict or execution count overflow.
    ///
    /// # Examples
    ///
    /// Merge two sections for the same test and source file while reading.
    ///
    /// ```rust
    /// use lcov::{Reader, Record, Report, report::ParseOptions};
    ///
    /// let input = "\
    /// TN:run
    /// SF:foo.c
    /// DA:1,2
    /// end_of_record
    /// TN:run
    /// SF:foo.c
    /// DA:1,3
    /// end_of_record
    /// ";
    /// let reader = Reader::new(input.as_bytes());
    /// let report = Report::from_reader_with_options(reader, &ParseOptions::STRICT)?;
    /// assert!(report.into_records().any(|record| matches!(
    ///     record,
    ///     Record::LineData {
    ///         line: 1,
    ///         count: 5,
    ///         ..
    ///     }
    /// )));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_reader_with_options<I, E>(
        iter: I,
        options: &ParseOptions,
    ) -> Result<Self, ParseError>
    where
        I: IntoIterator<Item = Result<Record, E>>,
        E: Into<ReadError>,
    {
        let merge_options = &options.merge_options;

        let mut parser = Parser::new(iter.into_iter().map(|item| item.map_err(Into::into)));
        let mut test_name = None;
        let mut sections = Sections::new();

        while parser.peek().map_err(ParseError::Read)?.is_some() {
            // Sometimes, lcov emits TN: records multiple times, so skip the first TN: record.
            while let Some(tn) = eat_if_matches!(parser, Record::TestName { name } => name) {
                test_name = Some(tn);
            }

            // Sometimes, lcov emit extra TN: records at the end of the tracefile.
            if parser.peek().map_err(ParseError::Read)?.is_none() {
                break;
            }

            let Some((key, value)) =
                section::parse(test_name.as_deref(), &mut parser, merge_options)?
            else {
                continue;
            };

            helper::merge_entry(&mut sections, key, value, merge_options)
                .map_err(MergeError::to_parse_error)?;
        }
        let report = Report { sections };
        Ok(report)
    }

    /// Reads LCOV records into a report using [`ParseOptions::DEFAULT`].
    ///
    /// # Errors
    ///
    /// Returns a [`ParseError`] if reading or parsing fails, or if function start lines
    /// or line checksums conflict.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Reader, Report};
    ///
    /// let input = "\
    /// TN:test_name
    /// SF:/path/to/source/file.rs
    /// DA:1,2
    /// DA:3,0
    /// DA:5,6
    /// LF:3
    /// LH:2
    /// end_of_record
    /// ";
    /// let reader = Reader::new(input.as_bytes());
    /// let report = Report::from_reader(reader)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_reader<I, E>(iter: I) -> Result<Self, ParseError>
    where
        I: IntoIterator<Item = Result<Record, E>>,
        E: Into<ReadError>,
    {
        let options = ParseOptions::DEFAULT;
        Self::from_reader_with_options(iter, &options)
    }

    /// Reads a report from LCOV text using the given options.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::from_reader_with_options`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Report, report::ParseOptions};
    ///
    /// let input = "\
    /// SF:foo.c
    /// DA:1,2
    /// end_of_record
    /// ";
    /// let report = Report::from_str_with_options(input, &ParseOptions::STRICT)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_str_with_options(input: &str, options: &ParseOptions) -> Result<Self, ParseError> {
        Self::from_bytes_with_options(input.as_bytes(), options)
    }

    /// Reads a report from UTF-8 LCOV bytes using the given options.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::from_reader_with_options`]. Invalid UTF-8 is
    /// reported as [`ParseError::Read`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Report, report::ParseOptions};
    ///
    /// let input = b"\
    /// SF:foo.c
    /// DA:1,2,first
    /// DA:1,3,second
    /// end_of_record
    /// ";
    /// let report = Report::from_bytes_with_options(input, &ParseOptions::LOOSE)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_bytes_with_options(
        input: &[u8],
        options: &ParseOptions,
    ) -> Result<Self, ParseError> {
        Self::from_reader_with_options(Reader::new(input), options)
    }

    /// Reads a report from UTF-8 LCOV bytes using [`ParseOptions::DEFAULT`].
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`Self::from_reader`]. Invalid UTF-8 is reported as
    /// [`ParseError::Read`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::Report;
    ///
    /// let input = b"\
    /// SF:foo.c
    /// DA:1,2
    /// end_of_record
    /// ";
    /// let report = Report::from_bytes(input)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_bytes(input: &[u8]) -> Result<Self, ParseError> {
        Self::from_bytes_with_options(input, &ParseOptions::DEFAULT)
    }

    /// Reads an LCOV tracefile into a report using the given options.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::Read`] if the file cannot be opened, or any error from
    /// [`Self::from_reader_with_options`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Report, report::ParseOptions};
    ///
    /// let report =
    ///     Report::from_file_with_options("tests/fixtures/report.info", &ParseOptions::LOOSE)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_file_with_options<P>(path: P, options: &ParseOptions) -> Result<Self, ParseError>
    where
        P: AsRef<Path>,
    {
        let reader = Reader::open_file(path)
            .map_err(ReadError::Io)
            .map_err(ParseError::Read)?;
        Self::from_reader_with_options(reader, options)
    }

    /// Reads an LCOV tracefile into a report using [`ParseOptions::DEFAULT`].
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::Read`] if the file cannot be opened. Once the file is
    /// open, returns the same errors as [`Self::from_reader`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::Report;
    ///
    /// let report = Report::from_file("tests/fixtures/report.info")?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn from_file<P>(path: P) -> Result<Self, ParseError>
    where
        P: AsRef<Path>,
    {
        Self::from_file_with_options(path, &ParseOptions::DEFAULT)
    }

    /// Merges another report into this report using the given options.
    ///
    /// # Errors
    ///
    /// Depending on the options, returns a [`MergeError`] for conflicting legacy
    /// function start lines, conflicting line checksums, or execution count overflow.
    /// On error, this report may already contain changes from the merge.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Report, report::MergeOptions};
    ///
    /// let mut report = Report::from_file("tests/fixtures/report.init.info")?;
    /// let incoming = Report::from_file("tests/fixtures/report.run.info")?;
    /// report.merge_with_options(incoming, &MergeOptions::STRICT)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn merge_with_options(
        &mut self,
        other: Self,
        options: &MergeOptions,
    ) -> Result<(), MergeError> {
        self.sections.merge_value(other.sections, options)
    }

    /// Merges a report into `self` using [`MergeOptions::CHECK_CONSISTENCY`].
    ///
    /// # Errors
    ///
    /// Returns [`MergeError::UnmatchedFunctionLine`] if two legacy entries for the
    /// same function provide different start lines, or [`MergeError::UnmatchedChecksum`]
    /// if two entries for the same line provide different checksums. On error, `self`
    /// may already contain changes from the merge.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::Report;
    ///
    /// let mut report = Report::from_file("tests/fixtures/report.init.info")?;
    /// report.merge(Report::from_file("tests/fixtures/report.run.info")?)?;
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn merge(&mut self, other: Self) -> Result<(), MergeError> {
        self.merge_with_options(other, &MergeOptions::CHECK_CONSISTENCY)
    }

    /// Merges a report into `self` using [`MergeOptions::LOOSE`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::Report;
    ///
    /// let mut report = Report::from_file("tests/fixtures/report.init.info")?;
    /// report.merge_lossy(Report::from_file("tests/fixtures/report.run.info")?);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn merge_lossy(&mut self, other: Self) {
        let _ = self.merge_with_options(other, &MergeOptions::LOOSE);
    }

    /// Creates an iterator over the report’s [LCOV records][Record].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::Report;
    ///
    /// let mut report = Report::from_file("tests/fixtures/report.info")?;
    /// // ... Manipulate report
    /// for record in report.into_records() {
    ///     println!("{}", record);
    /// }
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn into_records(self) -> IntoRecords {
        IntoRecords {
            iter: section::into_records(self.sections),
        }
    }
}

impl FromStr for Report {
    type Err = ParseError;

    /// Reads a report from LCOV text using [`ParseOptions::DEFAULT`].
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::from_str_with_options(input, &ParseOptions::DEFAULT)
    }
}

/// An iterator over [LCOV records][Record].
///
/// This `struct` is created by the [`into_records`] methods on [`Report`]. See its
/// documentation for more.
///
/// [`into_records`]: struct.Report.html#method.into_records
/// [`Report`]: struct.Report.html
pub struct IntoRecords {
    iter: Box<dyn Iterator<Item = Record>>,
}

impl fmt::Debug for IntoRecords {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "IntoIter {{ .. }}")
    }
}

impl Iterator for IntoRecords {
    type Item = Record;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }
}

trait MergeValue {
    fn merge_value(&mut self, other: Self, options: &MergeOptions) -> Result<(), MergeError>;
}

impl<K, V> MergeValue for BTreeMap<K, V>
where
    K: Ord,
    V: MergeValue,
{
    fn merge_value(&mut self, other: Self, options: &MergeOptions) -> Result<(), MergeError> {
        for (key, value) in other {
            match self.entry(key) {
                Entry::Vacant(e) => {
                    e.insert(value);
                }
                Entry::Occupied(mut e) => e.get_mut().merge_value(value, options)?,
            }
        }
        Ok(())
    }
}
