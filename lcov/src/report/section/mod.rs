//! A coverage information about a source file.
//!
//! Some coverage information is stored in a [`Sections`] as `BTreeMap` .
//!
//! [`Sections`]: ./type.Sections.html
use std::{collections::BTreeMap, iter, path::PathBuf};

use self::{
    branch::Branches,
    function::{Functions, Groups},
    line::Lines,
};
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
    /// Legacy function coverage information in the section.
    pub functions: Functions,
    /// LCOV 2.2+ function groups in the section, including legacy functions
    /// with a known location when the two formats are combined.
    pub function_groups: Groups,
    /// Branch coverage information in the section.
    pub branches: Branches,
    /// Line coverage information in the section.
    pub lines: Lines,
}

impl Value {
    /// Returns `true` if `self` has no coverage information.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.functions.is_empty()
            && self.function_groups.is_empty()
            && self.branches.is_empty()
            && self.lines.is_empty()
    }
}

impl MergeValue for Value {
    fn merge_value(&mut self, other: Self, options: &MergeOptions) -> Result<(), MergeError> {
        self.function_groups
            .merge_value(other.function_groups, options)?;
        self.functions.merge_value(other.functions, options)?;
        if !self.function_groups.is_empty() {
            function::promote_legacy(&mut self.functions, &mut self.function_groups, options)?;
        }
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
    let mut section = Value::default();
    let mut function_leaders = BTreeMap::new();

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
                    ..Default::default()
                };
                helper::merge_entry(&mut section.functions, key, value, merge_options)
                    .map_err(MergeError::to_parse_error)?;
            }
            Record::FunctionData { name, count } => {
                let key = function::Key { name };
                let value = function::Value {
                    count,
                    ..Default::default()
                };
                helper::merge_entry(&mut section.functions, key, value, merge_options)
                    .map_err(MergeError::to_parse_error)?;
            }
            Record::FunctionLeader {
                index,
                start_line,
                end_line,
            } => {
                if function_leaders
                    .insert(index, (start_line, end_line, false))
                    .is_some()
                {
                    return Err(ParseError::DuplicateFunctionLeader { index });
                }
            }
            Record::FunctionAlias { index, count, name } => {
                let (start_line, end_line, has_alias) = function_leaders
                    .get_mut(&index)
                    .ok_or(ParseError::UnknownFunctionLeader { index })?;
                *has_alias = true;
                let group = section.function_groups.entry(*start_line).or_default();
                group.end_line = group.end_line.max(*end_line);
                helper::merge_entry(&mut group.aliases, name, count, merge_options)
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
                helper::merge_entry(&mut section.branches, key, value, merge_options)
                    .map_err(MergeError::to_parse_error)?;
            }
            Record::LineData {
                line,
                count,
                checksum,
            } => {
                let key = line::Key { line };
                let value = line::Value { count, checksum };
                helper::merge_entry(&mut section.lines, key, value, merge_options)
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

    finish_function_groups(&mut section, &function_leaders, merge_options)?;

    let key = Key {
        test_name: test_name.unwrap_or_default().to_owned(),
        source_file: source_file.unwrap_or_default(),
    };
    // Ignore empty sections, as LCOV merge does.
    Ok((!section.is_empty()).then_some((key, section)))
}

fn finish_function_groups(
    section: &mut Value,
    leaders: &BTreeMap<u32, (u32, Option<u32>, bool)>,
    options: &MergeOptions,
) -> Result<(), ParseError> {
    if let Some((&index, _)) = leaders.iter().find(|(_, (_, _, has_alias))| !has_alias) {
        return Err(ParseError::MissingFunctionAlias { index });
    }
    if !section.function_groups.is_empty() {
        function::promote_legacy(
            &mut section.functions,
            &mut section.function_groups,
            options,
        )
        .map_err(MergeError::to_parse_error)?;
    }
    Ok(())
}

pub(crate) fn into_records(sections: Sections) -> Box<dyn Iterator<Item = Record>> {
    let iter = sections.into_iter().flat_map(|(key, value)| {
        let test_name = Record::TestName {
            name: key.test_name,
        };
        let source_file = Record::SourceFile {
            path: key.source_file,
        };
        let functions = if value.function_groups.is_empty() {
            function::into_records(value.functions)
        } else {
            Box::new(function::into_grouped_records(
                value.functions,
                value.function_groups,
            ))
        };
        iter::once(test_name)
            .chain(iter::once(source_file))
            .chain(functions)
            .chain(branch::into_records(value.branches))
            .chain(line::into_records(value.lines))
            .chain(iter::once(Record::EndOfRecord))
    });
    Box::new(iter)
}
