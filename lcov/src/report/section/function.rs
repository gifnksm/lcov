//! A coverage information about a function.
//!
//! Some coverage information is stored in a [`Functions`] as `BTreeMap` .
//!
//! [`Functions`]: ./type.Functions.html
use std::{collections::BTreeMap, iter};

use super::{MergeError, MergeValue, Record};
use crate::report::{MergeOptions, helper};

/// A map of coverage information about functions.
pub type Functions = BTreeMap<Key, Value>;

/// A key of a coverage information about a function.
///
/// This struct is used as a key of [`Functions`].
///
/// [`Functions`]: ./type.Functions.html
#[expect(clippy::exhaustive_structs)]
#[derive(Debug, Clone, Hash, Ord, PartialOrd, Eq, PartialEq)]
pub struct Key {
    /// Function name.
    pub name: String,
}

/// A value of a coverage information about a function.
///
/// This struct is used as a value of [`Functions`].
///
/// [`Functions`]: ./type.Functions.html
#[non_exhaustive]
#[derive(Debug, Copy, Clone, Default, Eq, PartialEq)]
pub struct Value {
    /// Line number of function start.
    pub start_line: Option<u32>,
    /// Execution count.
    pub count: u64,
}

impl MergeValue for Value {
    fn merge_value(&mut self, other: Self, options: &MergeOptions) -> Result<(), MergeError> {
        if other.start_line.is_some() {
            if !options.ignore_unmatched_function_line
                && self.start_line.is_some()
                && self.start_line != other.start_line
            {
                return Err(MergeError::UnmatchedFunctionLine);
            }

            self.start_line = other.start_line;
        }
        self.count = helper::add_u64(self.count, other.count, options)
            .map_err(|()| MergeError::FunctionCountOverflow)?;
        Ok(())
    }
}

pub(crate) fn into_records(functions: Functions) -> Box<dyn Iterator<Item = Record>> {
    enum Func {
        Line(String, u32),
        Data(String, u64),
        Found,
        Hit(u32),
    }

    if functions.is_empty() {
        return Box::new(iter::empty());
    }

    let found = u32::try_from(functions.len()).unwrap_or(u32::MAX);
    let mut functions = functions.into_iter().collect::<Vec<_>>();
    functions.sort_by_key(|(_, data)| data.start_line);

    let line = functions.clone().into_iter().filter_map(|(key, data)| {
        data.start_line
            .map(|start_line| Func::Line(key.name, start_line))
    });
    let count = functions
        .into_iter()
        .map(|(key, data)| Func::Data(key.name, data.count));
    let iter = line
        .chain(count)
        .chain(iter::once(Func::Found))
        .chain(iter::once(Func::Hit(0)))
        .scan(0, |hit_count, mut rec| {
            match rec {
                Func::Data(_, count) if count > 0 => {
                    *hit_count = u32::saturating_add(*hit_count, 1);
                }
                Func::Hit(ref mut hit) => *hit = *hit_count,
                Func::Line(..) | Func::Data(..) | Func::Found => {}
            }
            Some(rec)
        })
        .map(move |rec| match rec {
            Func::Line(name, start_line) => Record::FunctionName { name, start_line },
            Func::Data(name, count) => Record::FunctionData { name, count },
            Func::Found => Record::FunctionsFound { found },
            Func::Hit(hit) => Record::FunctionsHit { hit },
        });
    Box::new(iter)
}

/// A map of LCOV 2.2+ function groups, keyed by their start line.
pub type Groups = BTreeMap<u32, Group>;

/// Coverage for a group of function aliases at the same source location.
#[non_exhaustive]
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct Group {
    /// Line number of function end, if available.
    pub end_line: Option<u32>,
    /// Execution counts keyed by alias name.
    pub aliases: BTreeMap<String, u64>,
}

impl MergeValue for u64 {
    fn merge_value(&mut self, other: Self, options: &MergeOptions) -> Result<(), MergeError> {
        *self = helper::add_u64(*self, other, options)
            .map_err(|()| MergeError::FunctionCountOverflow)?;
        Ok(())
    }
}

impl MergeValue for Group {
    fn merge_value(&mut self, other: Self, options: &MergeOptions) -> Result<(), MergeError> {
        self.aliases.merge_value(other.aliases, options)?;
        self.end_line = self.end_line.max(other.end_line);
        Ok(())
    }
}

pub(crate) fn promote_legacy(
    functions: &mut Functions,
    groups: &mut Groups,
    options: &MergeOptions,
) -> Result<(), MergeError> {
    promote_functions(functions, groups, options, |_, value| value.start_line)?;
    if functions.is_empty() {
        return Ok(());
    }

    // A count-only FNDA can join a group if its alias has a unique location.
    let mut locations = BTreeMap::new();
    for (&start_line, group) in groups.iter() {
        for name in group.aliases.keys() {
            locations
                .entry(name.clone())
                .and_modify(|location| *location = None)
                .or_insert(Some(start_line));
        }
    }

    promote_functions(functions, groups, options, |key, _| {
        locations.get(&key.name).copied().flatten()
    })
}

fn promote_functions(
    functions: &mut Functions,
    groups: &mut Groups,
    options: &MergeOptions,
    locate: impl Fn(&Key, &Value) -> Option<u32>,
) -> Result<(), MergeError> {
    let mut result = Ok(());
    functions.retain(|key, value| {
        if result.is_err() || key.name.is_empty() {
            return true;
        }
        let Some(start_line) = locate(key, value) else {
            return true;
        };
        let aliases = &mut groups.entry(start_line).or_default().aliases;
        result = helper::merge_entry(aliases, key.name.clone(), value.count, options);
        result.is_err()
    });
    result
}

pub(crate) fn into_grouped_records(
    functions: Functions,
    groups: Groups,
) -> impl Iterator<Item = Record> {
    let mut found = functions.len();
    let mut hit = functions.values().filter(|value| value.count > 0).count();
    for group in groups.values().filter(|group| !group.aliases.is_empty()) {
        found = found.saturating_add(1);
        hit = hit.saturating_add(usize::from(group.aliases.values().any(|&count| count > 0)));
    }
    let found = u32::try_from(found).unwrap_or(u32::MAX);
    let hit = u32::try_from(hit).unwrap_or(u32::MAX);

    // Group IDs are local to a source-file section.
    let grouped_records = groups
        .into_iter()
        .filter(|(_, group)| !group.aliases.is_empty())
        .enumerate()
        .flat_map(|(index, (start_line, Group { end_line, aliases }))| {
            let index = u32::try_from(index).unwrap_or(u32::MAX);
            let leader = Record::FunctionLeader {
                index,
                start_line,
                end_line,
            };
            iter::once(leader).chain(
                aliases
                    .into_iter()
                    .map(move |(name, count)| Record::FunctionAlias { index, name, count }),
            )
        });
    // Keep any legacy FNDA whose location cannot be resolved.
    let ungrouped =
        functions
            .into_iter()
            .flat_map(|(Key { name }, Value { start_line, count })| {
                let definition = start_line.map(|start_line| Record::FunctionName {
                    name: name.clone(),
                    start_line,
                });
                definition
                    .into_iter()
                    .chain(iter::once(Record::FunctionData { name, count }))
            });
    grouped_records.chain(ungrouped).chain([
        Record::FunctionsFound { found },
        Record::FunctionsHit { hit },
    ])
}
