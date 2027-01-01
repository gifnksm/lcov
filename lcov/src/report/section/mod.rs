//! A coverage information about a source file.
//!
//! Some coverage information is stored in a [`Sections`] as `BTreeMap` .
//!
//! [`Sections`]: ./type.Sections.html
use std::{collections::BTreeMap, iter, path::PathBuf};

use self::{branch::Branches, function::Functions, line::Lines};
use super::{MergeError, MergeValue, ParseError, Parser, ReadError, Record, RecordKind};
use crate::report::{MergeOptions, helper};

pub mod branch;
pub mod function;
pub mod line;

/// A map of coverage information about source files.
pub type Sections = BTreeMap<Key, Value>;

/// A key of a coverage information about a source file.
///
/// This struct is used as a key of [`Sections`].
///
/// [`Sections`]: ./type.Sections.html
#[expect(clippy::exhaustive_structs)]
#[derive(Debug, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub struct Key {
    /// Name of the test.
    pub test_name: String,
    /// Path of the source file.
    pub source_file: PathBuf,
}

/// A value of a coverage information about a source file.
///
/// This struct is used as a value of [`Sections`].
///
/// [`Sections`]: ./type.Sections.html
#[non_exhaustive]
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct Value {
    /// Function coverage information in the section.
    pub functions: Functions,
    /// Branch coverage information in the section.
    pub branches: Branches,
    /// Line coverage information in the section.
    pub lines: Lines,
}

impl Value {
    /// Returns `true` if `self` has no coverage information.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.functions.is_empty() && self.branches.is_empty() && self.lines.is_empty()
    }
}

impl MergeValue for Value {
    fn merge_value(&mut self, other: Self, options: &MergeOptions) -> Result<(), MergeError> {
        self.functions.merge_value(other.functions, options)?;
        self.branches.merge_value(other.branches, options)?;
        self.lines.merge_value(other.lines, options)?;
        Ok(())
    }
}

pub(crate) fn parse<I>(
    test_name: Option<&str>,
    parser: &mut Parser<I, Record>,
    merge_options: &MergeOptions,
) -> Result<Option<(Key, Value)>, ParseError>
where
    I: Iterator<Item = Result<Record, ReadError>>,
{
    let mut source_file = None;
    let mut functions = Functions::default();
    let mut branches = Branches::default();
    let mut lines = Lines::default();

    loop {
        match parser.pop()?.ok_or(ParseError::UnexpectedEof)? {
            rec @ Record::TestName { .. } => {
                return Err(ParseError::UnexpectedRecord {
                    expected: RecordKind::EndOfRecord,
                    found: rec.kind(),
                });
            }
            Record::SourceFile { path } => source_file = Some(path),
            Record::FunctionName { name, start_line } => {
                let key = function::Key { name };
                let value = function::Value {
                    start_line: Some(start_line),
                    count: 0,
                };
                helper::merge_entry(&mut functions, key, value, merge_options)
                    .map_err(MergeError::to_parse_error)?;
            }
            Record::FunctionData { name, count } => {
                let key = function::Key { name };
                let value = function::Value {
                    start_line: None,
                    count,
                };
                helper::merge_entry(&mut functions, key, value, merge_options)
                    .map_err(MergeError::to_parse_error)?;
            }
            Record::BranchData {
                line,
                block,
                branch,
                taken,
            } => {
                let key = branch::Key {
                    line,
                    block,
                    branch,
                };
                let value = branch::Value { taken };
                helper::merge_entry(&mut branches, key, value, merge_options)
                    .map_err(MergeError::to_parse_error)?;
            }
            Record::LineData {
                line,
                count,
                checksum,
            } => {
                let key = line::Key { line };
                let value = line::Value { count, checksum };
                helper::merge_entry(&mut lines, key, value, merge_options)
                    .map_err(MergeError::to_parse_error)?;
            }
            Record::FunctionsFound { .. }
            | Record::FunctionsHit { .. }
            | Record::BranchesFound { .. }
            | Record::BranchesHit { .. }
            | Record::LinesFound { .. }
            | Record::LinesHit { .. } => {} // ignore
            Record::EndOfRecord => break,
        }
    }

    let key = Key {
        test_name: test_name.unwrap_or_default().to_owned(),
        source_file: source_file.unwrap_or_default(),
    };
    let value = Value {
        functions,
        branches,
        lines,
    };

    // If the new section contains no data, ignore it.
    // LCOV merge (`lcov -c -a XXX`) behaves the same way.
    if value.is_empty() {
        return Ok(None);
    }

    Ok(Some((key, value)))
}

pub(crate) fn into_records(sections: Sections) -> Box<dyn Iterator<Item = Record>> {
    let iter = sections.into_iter().flat_map(|(key, value)| {
        let test_name = Record::TestName {
            name: key.test_name,
        };
        let source_file = Record::SourceFile {
            path: key.source_file,
        };
        iter::once(test_name)
            .chain(iter::once(source_file))
            .chain(function::into_records(value.functions))
            .chain(branch::into_records(value.branches))
            .chain(line::into_records(value.lines))
            .chain(iter::once(Record::EndOfRecord))
    });
    Box::new(iter)
}
