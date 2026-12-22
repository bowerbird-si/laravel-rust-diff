// Ported from sebastian/diff 9.0.1 (a2df6626c1baf31d5a88674882a3072f151b5a26), BSD-3-Clause.

use std::fmt::Write;

use crate::differ::{DiffEntry, DiffEntryKind, NO_LINE_END_EOF_WARNING_TEXT};
use crate::error::DiffError;
use crate::output::DiffOutputBuilder;

/// Configuration options for [`StrictUnifiedDiffOutputBuilder`].
///
/// Mirrors the `$options` array accepted by
/// `SebastianBergmann\Diff\Output\StrictUnifiedDiffOutputBuilder::__construct()`.
///
/// Defaults match PHP:
/// - `add_line_numbers`: `true`
/// - `collapse_ranges`: `true`
/// - `common_line_threshold`: `6`
/// - `context_lines`: `3`
/// - `emit_diff_line_end_warning`: `false`
/// - `emit_no_line_end_eof_warning`: `true`
/// - `from_file`: `None`
/// - `from_file_date`: `None`
/// - `header`: `None`
/// - `to_file`: `None`
/// - `to_file_date`: `None`
///
/// Either `header` OR both `from_file` and `to_file` must be set before calling
/// [`StrictUnifiedDiffOutputBuilder::new`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StrictUnifiedDiffOptions {
    add_line_numbers: bool,
    collapse_ranges: bool,
    common_line_threshold: isize,
    context_lines: isize,
    emit_diff_line_end_warning: bool,
    emit_no_line_end_eof_warning: bool,
    from_file: Option<String>,
    from_file_date: Option<String>,
    header: Option<String>,
    to_file: Option<String>,
    to_file_date: Option<String>,
}

impl Default for StrictUnifiedDiffOptions {
    fn default() -> Self {
        Self {
            add_line_numbers: true,
            collapse_ranges: true,
            common_line_threshold: 6,
            context_lines: 3,
            emit_diff_line_end_warning: false,
            emit_no_line_end_eof_warning: true,
            from_file: None,
            from_file_date: None,
            header: None,
            to_file: None,
            to_file_date: None,
        }
    }
}

impl StrictUnifiedDiffOptions {
    /// Creates options with PHP's default values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates options pre-populated with `from_file` and `to_file`.
    #[must_use]
    pub fn for_files(from_file: impl Into<String>, to_file: impl Into<String>) -> Self {
        Self::default().with_from_file(from_file).with_to_file(to_file)
    }

    /// Creates options pre-populated with a verbatim `header`.
    #[must_use]
    pub fn with_custom_header(header: impl Into<String>) -> Self {
        Self::default().with_header(header)
    }

    /// Creates options configured for PHPUnit-style unified diffs
    /// (`--- Original\n+++ New\n`, `add_line_numbers = false`,
    /// `emit_diff_line_end_warning = true`).
    #[must_use]
    pub fn unified() -> Self {
        Self::for_files("Original", "New")
            .with_add_line_numbers(false)
            .with_emit_diff_line_end_warning(true)
    }

    /// Sets whether hunk headers include line numbers (`@@ -from,range +to,range @@`)
    /// or are rendered as `@@ @@` (`addLineNumbers`).
    #[must_use]
    pub const fn with_add_line_numbers(mut self, enabled: bool) -> Self {
        self.add_line_numbers = enabled;
        self
    }

    /// Sets whether single-line ranges omit `,1` (`collapseRanges`).
    #[must_use]
    pub const fn with_collapse_ranges(mut self, enabled: bool) -> Self {
        self.collapse_ranges = enabled;
        self
    }

    /// Sets the number of unchanged lines required to split hunks (`commonLineThreshold`).
    ///
    /// Must be strictly greater than zero; values `<= 0` fail validation in
    /// [`StrictUnifiedDiffOutputBuilder::new`].
    #[must_use]
    pub const fn with_common_line_threshold(mut self, threshold: isize) -> Self {
        self.common_line_threshold = threshold;
        self
    }

    /// Sets the number of context lines around each change (`contextLines`).
    ///
    /// Must be `>= 0`; negative values fail validation in
    /// [`StrictUnifiedDiffOutputBuilder::new`].
    #[must_use]
    pub const fn with_context_lines(mut self, lines: isize) -> Self {
        self.context_lines = lines;
        self
    }

    /// Sets whether `#Warning: Strings contain different line endings!` is rendered
    /// (`emitDiffLineEndWarning`).
    #[must_use]
    pub const fn with_emit_diff_line_end_warning(mut self, enabled: bool) -> Self {
        self.emit_diff_line_end_warning = enabled;
        self
    }

    /// Sets whether `\ No newline at end of file` markers are emitted
    /// (`emitNoLineEndEofWarning`).
    #[must_use]
    pub const fn with_emit_no_line_end_eof_warning(mut self, enabled: bool) -> Self {
        self.emit_no_line_end_eof_warning = enabled;
        self
    }

    /// Sets the original file name (`fromFile`).
    #[must_use]
    pub fn with_from_file(mut self, from_file: impl Into<String>) -> Self {
        self.from_file = Some(from_file.into());
        self
    }

    /// Sets the optional timestamp appended after `fromFile` (`fromFileDate`).
    #[must_use]
    pub fn with_from_file_date(mut self, date: impl Into<String>) -> Self {
        self.from_file_date = Some(date.into());
        self
    }

    /// Sets the target file name (`toFile`).
    #[must_use]
    pub fn with_to_file(mut self, to_file: impl Into<String>) -> Self {
        self.to_file = Some(to_file.into());
        self
    }

    /// Sets the optional timestamp appended after `toFile` (`toFileDate`).
    #[must_use]
    pub fn with_to_file_date(mut self, date: impl Into<String>) -> Self {
        self.to_file_date = Some(date.into());
        self
    }

    /// Sets a verbatim header taking precedence over `fromFile`/`toFile` (`header`).
    #[must_use]
    pub fn with_header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
        self
    }
}

/// Generates unified diffs (`diff -u` / `patch` / `git apply` compatible) with hunks.
///
/// Mirrors `SebastianBergmann\Diff\Output\StrictUnifiedDiffOutputBuilder` in PHP.
///
/// ```
/// use laravel_rust_diff_core::{Differ, StrictUnifiedDiffOutputBuilder};
///
/// let builder = StrictUnifiedDiffOutputBuilder::for_files("old.txt", "new.txt");
/// let differ = Differ::new(builder);
/// assert_eq!(
///     differ.diff("1\n2\n", "1\n3\n"),
///     "--- old.txt\n+++ new.txt\n@@ -1,2 +1,2 @@\n 1\n-2\n+3\n"
/// );
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StrictUnifiedDiffOutputBuilder {
    add_line_numbers: bool,
    collapse_ranges: bool,
    common_line_threshold: usize,
    context_lines: usize,
    emit_diff_line_end_warning: bool,
    emit_no_line_end_eof_warning: bool,
    header: String,
}

impl StrictUnifiedDiffOutputBuilder {
    /// Validates `options` and constructs a [`StrictUnifiedDiffOutputBuilder`].
    ///
    /// Mirrors `StrictUnifiedDiffOutputBuilder::__construct()`.
    ///
    /// # Errors
    ///
    /// Returns [`DiffError::InvalidConfiguration`] when `context_lines < 0`,
    /// `common_line_threshold <= 0`, or when `header` is omitted and either
    /// `from_file` or `to_file` is missing.
    pub fn new(options: StrictUnifiedDiffOptions) -> Result<Self, DiffError> {
        if options.context_lines < 0 {
            return Err(DiffError::invalid_configuration(
                "contextLines",
                "an int >= 0",
                format!("integer#{}", options.context_lines),
            ));
        }

        if options.common_line_threshold <= 0 {
            return Err(DiffError::invalid_configuration(
                "commonLineThreshold",
                "an int > 0",
                format!("integer#{}", options.common_line_threshold),
            ));
        }

        let header = if let Some(header) = options.header {
            header
        } else {
            let from_file = options
                .from_file
                .ok_or_else(|| DiffError::invalid_configuration("fromFile", "a string", "<null>"))?;
            let to_file = options
                .to_file
                .ok_or_else(|| DiffError::invalid_configuration("toFile", "a string", "<null>"))?;

            let mut h = String::new();
            h.push_str("--- ");
            h.push_str(&from_file);
            if let Some(ref date) = options.from_file_date {
                h.push('\t');
                h.push_str(date);
            }
            h.push_str("\n+++ ");
            h.push_str(&to_file);
            if let Some(ref date) = options.to_file_date {
                h.push('\t');
                h.push_str(date);
            }
            h.push('\n');
            h
        };

        Ok(Self {
            add_line_numbers: options.add_line_numbers,
            collapse_ranges: options.collapse_ranges,
            common_line_threshold: options.common_line_threshold as usize,
            context_lines: options.context_lines as usize,
            emit_diff_line_end_warning: options.emit_diff_line_end_warning,
            emit_no_line_end_eof_warning: options.emit_no_line_end_eof_warning,
            header,
        })
    }

    /// Infallible convenience constructor for `from_file` and `to_file` with defaults.
    #[must_use]
    pub fn for_files(from_file: impl Into<String>, to_file: impl Into<String>) -> Self {
        let mut header = String::new();
        header.push_str("--- ");
        header.push_str(&from_file.into());
        header.push_str("\n+++ ");
        header.push_str(&to_file.into());
        header.push('\n');

        Self {
            add_line_numbers: true,
            collapse_ranges: true,
            common_line_threshold: 6,
            context_lines: 3,
            emit_diff_line_end_warning: false,
            emit_no_line_end_eof_warning: true,
            header,
        }
    }

    /// Infallible convenience constructor with a custom verbatim `header` and defaults.
    #[must_use]
    pub fn with_header(header: impl Into<String>) -> Self {
        Self {
            add_line_numbers: true,
            collapse_ranges: true,
            common_line_threshold: 6,
            context_lines: 3,
            emit_diff_line_end_warning: false,
            emit_no_line_end_eof_warning: true,
            header: header.into(),
        }
    }

    /// Infallible convenience constructor matching PHPUnit-style unified diffs
    /// (`--- Original\n+++ New\n`, `@@ @@` headers, line-ending warnings enabled).
    #[must_use]
    pub fn unified() -> Self {
        Self {
            add_line_numbers: false,
            collapse_ranges: true,
            common_line_threshold: 6,
            context_lines: 3,
            emit_diff_line_end_warning: true,
            emit_no_line_end_eof_warning: true,
            header: "--- Original\n+++ New\n".to_owned(),
        }
    }

    fn write_diff_hunks(&self, output: &mut String, diff: &[DiffEntry<String>]) -> bool {
        // Track up to two synthetic "No newline at end of file" insertion points
        // without cloning `diff` or allocating a temporary Vec.
        let mut raw_markers = [0usize; 2];
        let mut marker_len = 0usize;

        if let Some(last) = diff.last() {
            if last.kind() == DiffEntryKind::Old {
                if !last.value().ends_with('\n') {
                    raw_markers[0] = diff.len();
                    marker_len = 1;
                }
            } else {
                let mut find_added = true;
                let mut find_removed = true;
                for i in (0..diff.len()).rev() {
                    let kind = diff[i].kind();
                    let matched = match kind {
                        DiffEntryKind::Added if find_added => {
                            find_added = false;
                            true
                        }
                        DiffEntryKind::Removed if find_removed => {
                            find_removed = false;
                            true
                        }
                        _ => false,
                    };

                    if matched {
                        if !diff[i].value().ends_with('\n') {
                            raw_markers[marker_len] = i + 1;
                            marker_len += 1;
                        }
                        if !find_added && !find_removed {
                            break;
                        }
                    }
                }
            }
        }

        // Convert original insertion offsets into sorted post-insertion indices.
        if marker_len == 2 {
            if raw_markers[0] > raw_markers[1] {
                raw_markers.swap(0, 1);
            }
            raw_markers[1] += 1;
        }
        let markers = &raw_markers[..marker_len];
        let virtual_len = diff.len() + marker_len;

        let cut_off = self.common_line_threshold.max(self.context_lines);
        let mut changed = false;
        let mut hunk_capture: Option<usize> = None;
        let mut same_count: usize = 0;
        let mut to_range: usize = 0;
        let mut from_range: usize = 0;
        let mut to_start: usize = 1;
        let mut from_start: usize = 1;

        for i in 0..virtual_len {
            let kind = match Self::virtual_entry(diff, markers, i) {
                Some(entry) => entry.kind(),
                None => DiffEntryKind::NoLineEndEofWarning,
            };

            if kind == DiffEntryKind::Old {
                let Some(capture) = hunk_capture else {
                    from_start += 1;
                    to_start += 1;
                    continue;
                };

                same_count += 1;
                to_range += 1;
                from_range += 1;

                if same_count == cut_off {
                    let context_start_offset = capture.min(self.context_lines);

                    self.write_hunk(
                        diff,
                        markers,
                        capture - context_start_offset,
                        i - cut_off + self.context_lines + 1,
                        from_start - context_start_offset,
                        from_range - cut_off + context_start_offset + self.context_lines,
                        to_start - context_start_offset,
                        to_range - cut_off + context_start_offset + self.context_lines,
                        output,
                        &mut changed,
                    );

                    from_start += from_range;
                    to_start += to_range;

                    hunk_capture = None;
                    same_count = 0;
                    to_range = 0;
                    from_range = 0;
                }

                continue;
            }

            same_count = 0;

            if kind == DiffEntryKind::NoLineEndEofWarning {
                continue;
            }

            changed = true;

            if hunk_capture.is_none() {
                hunk_capture = Some(i);
            }

            if kind == DiffEntryKind::Added {
                to_range += 1;
            }

            if kind == DiffEntryKind::Removed {
                from_range += 1;
            }
        }

        let Some(capture) = hunk_capture else {
            return changed;
        };

        let context_start_offset = capture.min(self.context_lines);
        let context_end_offset = same_count.min(self.context_lines);

        from_range = from_range.saturating_sub(same_count);
        to_range = to_range.saturating_sub(same_count);

        let last_i = virtual_len.saturating_sub(1);
        let diff_end_index = last_i
            .saturating_sub(same_count)
            .saturating_add(context_end_offset)
            .saturating_add(1)
            .min(virtual_len);

        self.write_hunk(
            diff,
            markers,
            capture - context_start_offset,
            diff_end_index,
            from_start - context_start_offset,
            from_range + context_start_offset + context_end_offset,
            to_start - context_start_offset,
            to_range + context_start_offset + context_end_offset,
            output,
            &mut changed,
        );

        changed
    }

    /// Returns `None` for a synthetic `NoLineEndEofWarning` marker inserted at
    /// `idx`, or `Some(entry)` borrowing directly from `diff`.
    fn virtual_entry<'a>(
        diff: &'a [DiffEntry<String>],
        markers: &[usize],
        idx: usize,
    ) -> Option<&'a DiffEntry<String>> {
        let mut before = 0usize;
        for &m in markers {
            if idx == m {
                return None;
            }
            if m < idx {
                before += 1;
            }
        }
        Some(&diff[idx - before])
    }

    #[allow(clippy::too_many_arguments)]
    fn write_hunk(
        &self,
        diff: &[DiffEntry<String>],
        markers: &[usize],
        diff_start_index: usize,
        diff_end_index: usize,
        from_start: usize,
        from_range: usize,
        to_start: usize,
        to_range: usize,
        output: &mut String,
        changed: &mut bool,
    ) {
        if self.add_line_numbers {
            let _ = write!(output, "@@ -{from_start}");
            if !self.collapse_ranges || from_range != 1 {
                let _ = write!(output, ",{from_range}");
            }
            let _ = write!(output, " +{to_start}");
            if !self.collapse_ranges || to_range != 1 {
                let _ = write!(output, ",{to_range}");
            }
            output.push_str(" @@\n");
        } else {
            output.push_str("@@ @@\n");
        }

        for idx in diff_start_index..diff_end_index {
            let Some(entry) = Self::virtual_entry(diff, markers, idx) else {
                if self.emit_no_line_end_eof_warning {
                    output.push_str(NO_LINE_END_EOF_WARNING_TEXT);
                } else {
                    output.push('\n');
                }
                continue;
            };
            match entry.kind() {
                DiffEntryKind::Added => {
                    *changed = true;
                    output.push('+');
                    output.push_str(entry.value());
                }
                DiffEntryKind::Removed => {
                    *changed = true;
                    output.push('-');
                    output.push_str(entry.value());
                }
                DiffEntryKind::Old => {
                    output.push(' ');
                    output.push_str(entry.value());
                }
                DiffEntryKind::NoLineEndEofWarning => {
                    if self.emit_no_line_end_eof_warning {
                        output.push_str(entry.value());
                    } else {
                        output.push('\n');
                    }
                }
                DiffEntryKind::DiffLineEndWarning => {
                    if self.emit_diff_line_end_warning {
                        output.push(' ');
                        output.push_str(entry.value());
                    }
                }
            }
        }
    }
}

impl DiffOutputBuilder for StrictUnifiedDiffOutputBuilder {
    fn get_diff(&self, diff: &[DiffEntry<String>]) -> String {
        if diff.is_empty() {
            return String::new();
        }

        let mut output = String::new();

        if !self.header.is_empty() {
            output.push_str(&self.header);
            if !self.header.ends_with('\n') {
                output.push('\n');
            }
        }

        let changed = self.write_diff_hunks(&mut output, diff);
        if !changed {
            return String::new();
        }

        if !output.ends_with('\n') && !output.ends_with('\r') {
            output.push('\n');
        }

        output
    }
}
