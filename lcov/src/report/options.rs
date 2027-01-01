/// Settings for reading a coverage report.
///
/// # Examples
///
/// Allow conflicting checksums while keeping the other strict checks enabled.
///
/// ```rust
/// use lcov::{Reader, Report, report::ParseOptions};
///
/// let input = "\
/// SF:foo.c
/// DA:1,2,first
/// end_of_record
/// SF:foo.c
/// DA:1,3,second
/// end_of_record
/// ";
/// let mut options = ParseOptions::STRICT;
/// options.merge_options.ignore_unmatched_checksum = true;
/// Report::from_reader_with_options(Reader::new(input.as_bytes()), &options)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct ParseOptions {
    /// Settings for combining coverage data while reading the report.
    pub merge_options: MergeOptions,
}

impl ParseOptions {
    /// The settings used by [`Report::from_reader`](super::Report::from_reader) and
    /// [`Report::from_file`](super::Report::from_file).
    pub const DEFAULT: Self = Self::CHECK_CONSISTENCY;

    /// Apply strict validation while reading a report.
    ///
    /// Uses [`MergeOptions::STRICT`] when combining coverage data. Count overflow
    /// currently returns an error.
    pub const STRICT: Self = Self {
        merge_options: MergeOptions::STRICT,
    };

    /// Check coverage data for consistency while reading a report.
    ///
    /// Uses [`MergeOptions::CHECK_CONSISTENCY`] when combining coverage data. Counts
    /// currently saturate at `u64::MAX` on overflow.
    pub const CHECK_CONSISTENCY: Self = Self {
        merge_options: MergeOptions::CHECK_CONSISTENCY,
    };

    /// Allow conflicting coverage data while reading a report.
    ///
    /// Uses [`MergeOptions::LOOSE`] when combining coverage data. Counts currently
    /// saturate at `u64::MAX` on overflow.
    pub const LOOSE: Self = Self {
        merge_options: MergeOptions::LOOSE,
    };
}

/// Controls how conflicts and count overflow are handled when combining coverage
/// data.
///
/// # Examples
///
/// Use loose merging to accept different start lines for the same function.
///
/// ```rust
/// use lcov::{Reader, Report, report::MergeOptions};
///
/// let first = "\
/// SF:foo.c
/// FN:1,foo
/// FNDA:2,foo
/// end_of_record
/// ";
/// let second = "\
/// SF:foo.c
/// FN:2,foo
/// FNDA:3,foo
/// end_of_record
/// ";
/// let mut report = Report::from_reader(Reader::new(first.as_bytes()))?;
/// let incoming = Report::from_reader(Reader::new(second.as_bytes()))?;
/// report.merge_with_options(incoming, &MergeOptions::LOOSE)?;
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeOptions {
    /// Accept conflicting start lines for the same function and keep the later line.
    pub ignore_unmatched_function_line: bool,
    /// Accept conflicting checksums for the same source line and keep the later
    /// checksum.
    pub ignore_unmatched_checksum: bool,
    /// Saturate execution counts at `u64::MAX` on overflow.
    pub saturate_on_overflow: bool,
}

impl MergeOptions {
    /// Apply strict validation when combining coverage data.
    ///
    /// Currently rejects conflicting function start lines, conflicting line checksums,
    /// and count overflow.
    pub const STRICT: Self = Self {
        ignore_unmatched_function_line: false,
        ignore_unmatched_checksum: false,
        saturate_on_overflow: false,
    };
    /// Check coverage data for consistency when combining it.
    ///
    /// Currently rejects conflicting function start lines and line checksums. Counts
    /// saturate at `u64::MAX` on overflow.
    pub const CHECK_CONSISTENCY: Self = Self {
        ignore_unmatched_function_line: false,
        ignore_unmatched_checksum: false,
        saturate_on_overflow: true,
    };
    /// Allow conflicts when combining coverage data.
    ///
    /// Currently keeps the incoming function start line or line checksum on conflicts.
    /// Counts saturate at `u64::MAX` on overflow.
    pub const LOOSE: Self = Self {
        ignore_unmatched_function_line: true,
        ignore_unmatched_checksum: true,
        saturate_on_overflow: true,
    };
}
