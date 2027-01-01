//! A coverage information about a line.
//!
//! Some coverage information is stored in a [`Lines`] as `BTreeMap` .
//!
//! [`Lines`]: ./type.Linesh.html
use std::{collections::BTreeMap, iter};

use super::{MergeError, MergeValue, Record};
use crate::report::{MergeOptions, helper};

/// A map of coverage information about lines.
pub type Lines = BTreeMap<Key, Value>;

/// A key of a coverage information about a line.
///
/// This struct is used as a key of [`Lines`].
///
/// [`Lines`]: ./type.Lines.html
#[expect(clippy::exhaustive_structs)]
#[derive(Debug, Copy, Clone, Hash, Ord, PartialOrd, Eq, PartialEq)]
pub struct Key {
    /// Line number.
    pub line: u32,
}

/// A value of a coverage information about a line.
///
/// This struct is used as a value of [`Lines`].
///
/// [`Lines`]: ./type.Lines.html
#[non_exhaustive]
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct Value {
    /// Execution count.
    pub count: u64,
    /// Checksum for each instrumented line.
    pub checksum: Option<String>,
}

impl MergeValue for Value {
    fn merge_value(&mut self, other: Self, options: &MergeOptions) -> Result<(), MergeError> {
        if other.checksum.is_some() {
            if !options.ignore_unmatched_checksum
                && self.checksum.is_some()
                && self.checksum != other.checksum
            {
                return Err(MergeError::UnmatchedChecksum);
            }

            self.checksum = other.checksum;
        }
        self.count = helper::add_u64(self.count, other.count, options)
            .map_err(|()| MergeError::LineCountOverflow)?;
        Ok(())
    }
}

pub(crate) fn into_records(lines: Lines) -> Box<dyn Iterator<Item = Record>> {
    enum Line {
        Data((Key, Value)),
        Found,
        Hit(u32),
    }

    if lines.is_empty() {
        return Box::new(iter::empty());
    }

    let found = u32::try_from(lines.len()).unwrap_or(u32::MAX);
    let iter = lines
        .into_iter()
        .map(Line::Data)
        .chain(iter::once(Line::Found))
        .chain(iter::once(Line::Hit(0)))
        .scan(0, |hit_count, mut rec| {
            match rec {
                Line::Data((_, ref data)) => {
                    if data.count > 0 {
                        *hit_count = u32::saturating_add(*hit_count, 1);
                    }
                }
                Line::Found => {}
                Line::Hit(ref mut hit) => *hit = *hit_count,
            }
            Some(rec)
        })
        .map(move |rec| match rec {
            Line::Data((key, data)) => Record::LineData {
                line: key.line,
                count: data.count,
                checksum: data.checksum,
            },
            Line::Found => Record::LinesFound { found },
            Line::Hit(hit) => Record::LinesHit { hit },
        });

    Box::new(iter)
}
