//! A [`Section`] filter that extracts only the records related to the specified
//! line numbers.
//!
//! See [`LineNum`] documentation for more.
//!
//! [`Section`]: ../../report/section/index.html
//! [`LineNum`]: struct.LineNum.html
use std::{
    collections::{BTreeMap, Bound, btree_map::Entry},
    iter::{self, Extend, FromIterator},
    mem, ops,
};

use super::FilterMap;
use crate::report::section;

/// A [`Section`] filter that extracts only the records related to the specified
/// line numbers.
///
/// This filter is useful for measuring the coverage of the part changed by a
/// specific commit.
///
/// See [`LineNum::apply`] for an example of filtering a report.
///
/// [`Section`]: ../../report/section/index.html
#[derive(Debug, Clone, Default, Eq, PartialEq)]
pub struct LineNum {
    start2end: BTreeMap<u32, u32>,
}

impl LineNum {
    /// Creates an empty filter.
    ///
    /// An empty filter filters out all records.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::filter::line_num::LineNum;
    ///
    /// let filter = LineNum::new();
    /// ```
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Inserts a range of lines that those coverage information should be yielded.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use lcov::filter::line_num::LineNum;
    ///
    /// let mut filter = LineNum::new();
    ///
    /// filter.insert(3..4);
    /// filter.insert(7..10);
    /// ```
    pub fn insert<R>(&mut self, range: R)
    where
        R: Into<Range>,
    {
        self.extend(iter::once(range));
    }

    /// Applies the filter to `section`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use std::{collections::HashMap, iter::FromIterator, path::PathBuf};
    ///
    /// use lcov::{
    ///     Report,
    ///     filter::{FilterMap, LineNum},
    /// };
    ///
    /// let input = "\
    /// SF:foo.rs
    /// DA:1,1
    /// DA:8,1
    /// end_of_record
    /// ";
    /// let mut report = input.parse::<Report>()?;
    ///
    /// // Setup the filter.
    /// let mut filter = HashMap::new();
    /// filter.insert(
    ///     PathBuf::from("foo.rs"),
    ///     LineNum::from_iter([0..5, 10..20].iter().cloned()),
    /// );
    ///
    /// // Filters the coverage information.
    /// report.sections.filter_map(|(key, mut value)| {
    ///     filter.get(&key.source_file).and_then(|filter| {
    ///         filter.apply(&mut value);
    ///         if value.is_empty() {
    ///             None
    ///         } else {
    ///             Some((key, value))
    ///         }
    ///     })
    /// });
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn apply(&self, section: &mut section::Value) {
        let mut functions = mem::take(&mut section.functions)
            .into_iter()
            .filter_map(|(key, value)| {
                value
                    .start_line
                    .map(|start_line| (start_line, 0, key, value))
            })
            .collect::<Vec<_>>();
        functions.sort_by_key(|&(start_line, _, _, _)| start_line);
        {
            let mut end = u32::MAX;
            for data in functions.iter_mut().rev() {
                data.1 = end;
                end = u32::saturating_sub(data.0, 1);
            }
        }
        let functions = functions
            .into_iter()
            .filter_map(|(start_line, end_line, key, value)| {
                if self.contains(Range::new(start_line, end_line)) {
                    Some((key, value))
                } else {
                    None
                }
            });
        section.functions.extend(functions);

        let mut inferred_end = u32::MAX;
        section.function_groups = mem::take(&mut section.function_groups)
            .into_iter()
            .rev()
            .filter(|(start_line, group)| {
                let end_line = group.end_line.unwrap_or(inferred_end);
                inferred_end = start_line.saturating_sub(1);
                self.contains(Range::new(*start_line, end_line))
            })
            .collect();

        section.branches.filter_map(|(key, value)| {
            if self.contains(Range::from_line(key.line)) {
                Some((key, value))
            } else {
                None
            }
        });
        section.lines.filter_map(|(key, value)| {
            if self.contains(Range::from_line(key.line)) {
                Some((key, value))
            } else {
                None
            }
        });
    }

    fn contains<R>(&self, range: R) -> bool
    where
        R: Into<Range>,
    {
        let range = range.into();
        self.start2end
            .range((Bound::Unbounded, Bound::Included(range.end)))
            .next_back()
            .is_some_and(|(&_start, &end)| end >= range.start)
    }

    fn normalize(&mut self) {
        let mut iter = mem::take(&mut self.start2end)
            .into_iter()
            .map(|(start, end)| Range::new(start, end));
        let Some(mut cur_range) = iter.next() else {
            return;
        };
        for range in iter {
            cur_range = cur_range.join(range).unwrap_or_else(|| {
                self.start2end.insert(cur_range.start, cur_range.end);
                range
            });
        }
        self.start2end.insert(cur_range.start, cur_range.end);

        debug_assert!(self.start2end.iter().all(|(s, e)| s <= e));
    }
}

impl<R> FromIterator<R> for LineNum
where
    R: Into<Range>,
{
    fn from_iter<T>(iter: T) -> Self
    where
        T: IntoIterator<Item = R>,
    {
        let mut ranges = Self::new();
        ranges.extend(iter);
        ranges.normalize();
        ranges
    }
}

impl<R> Extend<R> for LineNum
where
    R: Into<Range>,
{
    fn extend<T>(&mut self, iter: T)
    where
        T: IntoIterator<Item = R>,
    {
        let iter = iter.into_iter().map(R::into).filter(|r| r.is_valid());
        for range in iter {
            match self.start2end.entry(range.start) {
                Entry::Vacant(e) => {
                    e.insert(range.end);
                }
                Entry::Occupied(mut e) => {
                    let rend = e.get_mut();
                    *rend = u32::max(*rend, range.end);
                }
            }
        }
        self.normalize();
    }
}

/// A range of lines.
#[derive(Debug, Copy, Clone, Default, Eq, PartialEq)]
pub struct Range {
    start: u32,
    end: u32,
}

impl From<ops::Range<u32>> for Range {
    fn from(range: ops::Range<u32>) -> Self {
        Range::new(range.start, u32::saturating_sub(range.end, 1))
    }
}

impl From<ops::RangeFrom<u32>> for Range {
    fn from(range: ops::RangeFrom<u32>) -> Self {
        Range::new(range.start, u32::MAX)
    }
}

impl From<ops::RangeTo<u32>> for Range {
    fn from(range: ops::RangeTo<u32>) -> Self {
        Range::new(0, u32::saturating_sub(range.end, 1))
    }
}

impl From<ops::RangeFull> for Range {
    fn from(_: ops::RangeFull) -> Self {
        Range::new(0, u32::MAX)
    }
}

impl Range {
    fn new(start: u32, end: u32) -> Self {
        Range { start, end }
    }

    /// Creates a range which contains one line.
    #[must_use]
    pub fn from_line(line: u32) -> Self {
        Range {
            start: line,
            end: line,
        }
    }

    fn is_valid(self) -> bool {
        self.start <= self.end
    }

    fn join(self, other: Self) -> Option<Self> {
        if !self.is_valid() {
            return Some(other);
        }
        if !other.is_valid() {
            return Some(self);
        }

        if u32::saturating_add(other.end, 1) < self.start
            || u32::saturating_add(self.end, 1) < other.start
        {
            return None;
        }
        let start = u32::min(self.start, other.start);
        let end = u32::max(self.end, other.end);
        Some(Self::new(start, end))
    }
}

#[cfg(test)]
mod tests {
    use super::{LineNum, Range};
    use crate::Report;

    #[test]
    fn join() {
        fn check(expect: Option<(u32, u32)>, range1: (u32, u32), range2: (u32, u32)) {
            let range1 = Range::new(range1.0, range1.1);
            let range2 = Range::new(range2.0, range2.1);
            let expect = expect.map(|expect| Range::new(expect.0, expect.1));
            assert_eq!(expect, range1.join(range2));
            assert_eq!(expect, range2.join(range1));
            assert_eq!(Some(range1), range1.join(range1));
            assert_eq!(Some(range2), range2.join(range2));
        }
        let max = u32::MAX;
        check(Some((0, 3)), (0, 1), (1, 3));
        check(Some((0, 3)), (0, 1), (2, 3));
        check(Some((0, 3)), (0, 2), (1, 3));
        check(Some((0, 3)), (0, 3), (1, 2));
        check(Some((0, 4)), (0, 0), (0, 4));
        check(Some((0, max)), (0, max), (100, 400));
    }

    #[test]
    fn insert() {
        fn check(file: &LineNum, start2end: &[(u32, u32)]) {
            assert_eq!(file.start2end, start2end.iter().copied().collect());
        }

        let mut file = LineNum::default();
        file.insert(Range::new(10, 10));
        check(&file, &[(10, 10)]);
        file.insert(Range::new(15, 20));
        check(&file, &[(10, 10), (15, 20)]);
        file.insert(Range::new(15, 40));
        check(&file, &[(10, 10), (15, 40)]);
        file.insert(Range::new(10, 40));
        check(&file, &[(10, 40)]);
        file.insert(Range::new(50, 100));
        check(&file, &[(10, 40), (50, 100)]);
    }

    #[test]
    fn contains() {
        fn gen_file(i: u32, n: u32) -> (LineNum, Vec<bool>) {
            let map = (0..n).map(|j| (i & (1 << j)) != 0).collect::<Vec<_>>();
            let mut file = LineNum::default();
            for (i, &f) in map.iter().enumerate() {
                if f {
                    file.insert(Range::new(
                        u32::try_from(i).unwrap(),
                        u32::try_from(i).unwrap(),
                    ));
                }
            }
            file.normalize();
            (file, map)
        }

        let n = 8;
        for i in 0..(2u32.pow(n)) {
            let (file, map) = gen_file(i, n);
            for start in 0..n {
                for end in start..n {
                    let res = file.contains(Range::new(start, end));
                    let cmp = map[(start as usize)..((end + 1) as usize)]
                        .iter()
                        .any(|&f| f);
                    assert_eq!(res, cmp);
                }
            }
        }
    }

    #[test]
    fn line_filter_keeps_all_aliases_in_a_group() {
        let input = include_str!("../../tests/fixtures/report.function-aliases.info");
        let mut report: Report = input.parse().unwrap();
        let section = report.sections.values_mut().next().unwrap();
        let filter: LineNum = [3..4, 7..8].into_iter().collect();
        filter.apply(section);
        let names: Vec<_> = section.function_groups[&1]
            .aliases
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(names, ["foo", "foo<int, char>"]);
        assert_eq!(section.function_groups.len(), 1);

        let mut report: Report = input.parse().unwrap();
        let section = report.sections.values_mut().next().unwrap();
        let mut filter = LineNum::new();
        filter.insert(7..8);
        filter.apply(section);
        assert!(section.function_groups.is_empty());
    }
}
