use super::RecordKind;
use crate::reader;

/// All possible errors that can occur when parsing LCOV records.
#[non_exhaustive]
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    /// An error indicating that reading record operation failed.
    ///
    /// This error occurs when the underlying reader returns an error.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Reader, Report, report::ParseError};
    /// let result = Report::from_reader(Reader::new("FOO:1,2,3".as_bytes()));
    /// assert!(matches!(result, Err(ParseError::Read(_))));
    /// ```
    #[error("failed to read record: {_0}")]
    Read(#[from] reader::Error),

    /// An error indicating that unexpected kind of record is read.
    ///
    /// This error occurs when the LCOV tracefile (or underlying reader) contains
    /// invalid record sequence.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Reader, RecordKind, Report, report::ParseError};
    /// let input = "\
    /// TN:test_name
    /// SF:/usr/include/stdio.h
    /// TN:next_test
    /// ";
    /// let result = Report::from_reader(Reader::new(input.as_bytes()));
    /// assert!(matches!(
    ///     result,
    ///     Err(ParseError::UnexpectedRecord {
    ///         found: RecordKind::TestName,
    ///         expected: RecordKind::EndOfRecord
    ///     })
    /// ));
    /// ```
    #[error("unexpected record found `{found}`, expected `{expected}`")]
    UnexpectedRecord {
        /// found record kind
        found: RecordKind,
        /// expected record kind
        expected: RecordKind,
    },

    /// An error indicating that unexpected "end of file".
    ///
    /// This error occurs when the LCOV tracefile (or underlying reader) contains
    /// invalid record sequence.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Reader, Report, report::ParseError};
    /// let input = "\
    /// TN:test_name
    /// SF:/usr/include/stdio.h
    /// ";
    /// let result = Report::from_reader(Reader::new(input.as_bytes()));
    /// assert!(matches!(result, Err(ParseError::UnexpectedEof)));
    /// ```
    #[error("unexpected end of file")]
    UnexpectedEof,

    /// Records give different start lines for the same function in a report section.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Reader, Report, report::ParseError};
    ///
    /// let input = "\
    /// SF:foo.c
    /// FN:3,foo
    /// end_of_record
    /// SF:foo.c
    /// FN:4,foo
    /// end_of_record
    /// ";
    /// let result = Report::from_reader(Reader::new(input.as_bytes()));
    /// assert!(matches!(result, Err(ParseError::UnmatchedFunctionLine)));
    /// ```
    #[error("unmatched start line of function")]
    UnmatchedFunctionLine,

    /// Coverage data for the same test, source file, and line contains conflicting
    /// checksums.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Reader, Report, report::ParseError};
    ///
    /// let input = "\
    /// SF:foo.c
    /// DA:1,2,first
    /// DA:1,3,second
    /// end_of_record
    /// ";
    /// let result = Report::from_reader(Reader::new(input.as_bytes()));
    /// assert!(matches!(result, Err(ParseError::UnmatchedChecksum)));
    /// ```
    #[error("unmatched checksum")]
    UnmatchedChecksum,

    /// Adding execution counts for the same function exceeds `u64::MAX`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{
    ///     Reader, Report,
    ///     report::{ParseError, ParseOptions},
    /// };
    ///
    /// let input = format!(
    ///     "\
    /// SF:foo.c
    /// FN:1,foo
    /// FNDA:{},foo
    /// FNDA:1,foo
    /// end_of_record
    /// ",
    ///     u64::MAX
    /// );
    /// let reader = Reader::new(input.as_bytes());
    /// let result = Report::from_reader_with_options(reader, &ParseOptions::STRICT);
    /// assert!(matches!(result, Err(ParseError::FunctionCountOverflow)));
    /// ```
    #[error("overflow occurred while merging function counts")]
    FunctionCountOverflow,

    /// Adding execution counts for the same branch exceeds `u64::MAX`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{
    ///     Reader, Report,
    ///     report::{ParseError, ParseOptions},
    /// };
    ///
    /// let input = format!(
    ///     "\
    /// SF:foo.c
    /// BRDA:1,0,0,{}
    /// end_of_record
    /// SF:foo.c
    /// BRDA:1,0,0,1
    /// end_of_record
    /// ",
    ///     u64::MAX
    /// );
    /// let reader = Reader::new(input.as_bytes());
    /// let result = Report::from_reader_with_options(reader, &ParseOptions::STRICT);
    /// assert!(matches!(result, Err(ParseError::BranchCountOverflow)));
    /// ```
    #[error("overflow occurred while merging branch counts")]
    BranchCountOverflow,

    /// Adding execution counts for the same line exceeds `u64::MAX`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{
    ///     Reader, Report,
    ///     report::{ParseError, ParseOptions},
    /// };
    ///
    /// let input = format!(
    ///     "\
    /// SF:foo.c
    /// DA:1,{}
    /// end_of_record
    /// SF:foo.c
    /// DA:1,1
    /// end_of_record
    /// ",
    ///     u64::MAX
    /// );
    /// let reader = Reader::new(input.as_bytes());
    /// let result = Report::from_reader_with_options(reader, &ParseOptions::STRICT);
    /// assert!(matches!(result, Err(ParseError::LineCountOverflow)));
    /// ```
    #[error("overflow occurred while merging line counts")]
    LineCountOverflow,
}

/// All possible errors that can occur when merging LCOV records.
#[non_exhaustive]
#[derive(Debug, Copy, Clone, Eq, PartialEq, thiserror::Error)]
pub enum MergeError {
    /// An error indicating that start line of functions are not same.
    ///
    /// This error occurs when merging not compatible LCOV tracefiles.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Reader, Report, report::MergeError};
    /// let input1 = "\
    /// TN:test_name
    /// SF:foo.c
    /// FN:3,foo
    /// end_of_record
    /// ";
    /// let input2 = "\
    /// TN:test_name
    /// SF:foo.c
    /// FN:4,foo
    /// end_of_record
    /// ";
    /// let mut report1 = Report::from_reader(Reader::new(input1.as_bytes()))?;
    /// let report2 = Report::from_reader(Reader::new(input2.as_bytes()))?;
    /// let result = report1.merge(report2);
    /// assert!(matches!(result, Err(MergeError::UnmatchedFunctionLine)));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[error("unmatched start line of function")]
    UnmatchedFunctionLine,

    /// An error indicating that checksum of lines are not same.
    ///
    /// This error occurs when merging not compatible LCOV tracefiles.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{Reader, Report, report::MergeError};
    /// let input1 = "\
    /// TN:test_name
    /// SF:foo.c
    /// DA:4,1,valid_checksum
    /// end_of_record
    /// ";
    /// let input2 = "\
    /// TN:test_name
    /// SF:foo.c
    /// DA:4,4,invalid_checksum
    /// end_of_record
    /// ";
    /// let mut report1 = Report::from_reader(Reader::new(input1.as_bytes()))?;
    /// let report2 = Report::from_reader(Reader::new(input2.as_bytes()))?;
    /// let result = report1.merge(report2);
    /// assert!(matches!(result, Err(MergeError::UnmatchedChecksum)));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[error("unmatched checksum")]
    UnmatchedChecksum,

    /// Adding execution counts for the same function exceeds `u64::MAX`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{
    ///     Reader, Report,
    ///     report::{MergeError, MergeOptions},
    /// };
    ///
    /// let first = format!(
    ///     "\
    /// SF:foo.c
    /// FN:1,foo
    /// FNDA:{},foo
    /// end_of_record
    /// ",
    ///     u64::MAX
    /// );
    /// let second = "\
    /// SF:foo.c
    /// FN:1,foo
    /// FNDA:1,foo
    /// end_of_record
    /// ";
    /// let mut report = Report::from_reader(Reader::new(first.as_bytes()))?;
    /// let incoming = Report::from_reader(Reader::new(second.as_bytes()))?;
    /// let result = report.merge_with_options(incoming, &MergeOptions::STRICT);
    /// assert!(matches!(result, Err(MergeError::FunctionCountOverflow)));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[error("overflow occurred while merging function counts")]
    FunctionCountOverflow,

    /// Adding execution counts for the same branch exceeds `u64::MAX`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{
    ///     Reader, Report,
    ///     report::{MergeError, MergeOptions},
    /// };
    ///
    /// let first = format!(
    ///     "\
    /// SF:foo.c
    /// BRDA:1,0,0,{}
    /// end_of_record
    /// ",
    ///     u64::MAX
    /// );
    /// let second = "\
    /// SF:foo.c
    /// BRDA:1,0,0,1
    /// end_of_record
    /// ";
    /// let mut report = Report::from_reader(Reader::new(first.as_bytes()))?;
    /// let incoming = Report::from_reader(Reader::new(second.as_bytes()))?;
    /// let result = report.merge_with_options(incoming, &MergeOptions::STRICT);
    /// assert!(matches!(result, Err(MergeError::BranchCountOverflow)));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[error("overflow occurred while merging branch counts")]
    BranchCountOverflow,

    /// Adding execution counts for the same line exceeds `u64::MAX`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::{
    ///     Reader, Report,
    ///     report::{MergeError, MergeOptions},
    /// };
    ///
    /// let first = format!(
    ///     "\
    /// SF:foo.c
    /// DA:1,{}
    /// end_of_record
    /// ",
    ///     u64::MAX
    /// );
    /// let second = "\
    /// SF:foo.c
    /// DA:1,1
    /// end_of_record
    /// ";
    /// let mut report = Report::from_reader(Reader::new(first.as_bytes()))?;
    /// let incoming = Report::from_reader(Reader::new(second.as_bytes()))?;
    /// let result = report.merge_with_options(incoming, &MergeOptions::STRICT);
    /// assert!(matches!(result, Err(MergeError::LineCountOverflow)));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[error("overflow occurred while merging line counts")]
    LineCountOverflow,
}

impl MergeError {
    pub(crate) fn to_parse_error(self) -> ParseError {
        match self {
            MergeError::UnmatchedFunctionLine => ParseError::UnmatchedFunctionLine,
            MergeError::UnmatchedChecksum => ParseError::UnmatchedChecksum,
            MergeError::FunctionCountOverflow => ParseError::FunctionCountOverflow,
            MergeError::BranchCountOverflow => ParseError::BranchCountOverflow,
            MergeError::LineCountOverflow => ParseError::LineCountOverflow,
        }
    }
}
