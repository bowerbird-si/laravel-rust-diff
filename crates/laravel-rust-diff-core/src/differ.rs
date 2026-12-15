// Ported from sebastian/diff 9.0.1 (a2df6626c1baf31d5a88674882a3072f151b5a26), BSD-3-Clause.

use crate::myers::MyersDiff;
use crate::output::DiffOutputBuilder;

/// Warning line inserted by [`Differ`] when inputs use different line endings.
///
/// Mirrors the warning string emitted with `Differ::DIFF_LINE_END_WARNING` in PHP.
pub const DIFF_LINE_END_WARNING_TEXT: &str = "#Warning: Strings contain different line endings!\n";

/// Marker inserted by [`crate::StrictUnifiedDiffOutputBuilder`] when the trailing line
/// has no terminating `\n`.
///
/// Mirrors the marker string emitted with `Differ::NO_LINE_END_EOF_WARNING` in PHP.
pub const NO_LINE_END_EOF_WARNING_TEXT: &str = "\n\\ No newline at end of file\n";

/// Operation tag for an entry returned by [`Differ::diff_to_array`] and
/// [`MyersDiff::calculate`].
///
/// Mirrors the `Differ::OLD`, `Differ::ADDED`, `Differ::REMOVED`,
/// `Differ::DIFF_LINE_END_WARNING`, and `Differ::NO_LINE_END_EOF_WARNING`
/// constants in `sebastian/diff`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum DiffEntryKind {
    /// Unchanged token (`Differ::OLD = 0`).
    Old,
    /// Added token (`Differ::ADDED = 1`).
    Added,
    /// Removed token (`Differ::REMOVED = 2`).
    Removed,
    /// Line-ending mismatch warning (`Differ::DIFF_LINE_END_WARNING = 3`).
    DiffLineEndWarning,
    /// Missing trailing newline warning (`Differ::NO_LINE_END_EOF_WARNING = 4`).
    NoLineEndEofWarning,
}

impl DiffEntryKind {
    /// Returns the numeric code used by `SebastianBergmann\Diff\Differ` in PHP.
    #[must_use]
    pub const fn as_php_code(self) -> u8 {
        match self {
            Self::Old => 0,
            Self::Added => 1,
            Self::Removed => 2,
            Self::DiffLineEndWarning => 3,
            Self::NoLineEndEofWarning => 4,
        }
    }

    /// Returns `true` when this entry is unchanged (`Differ::OLD`).
    #[must_use]
    pub const fn is_old(self) -> bool {
        matches!(self, Self::Old)
    }

    /// Returns `true` when this entry was added (`Differ::ADDED`).
    #[must_use]
    pub const fn is_added(self) -> bool {
        matches!(self, Self::Added)
    }

    /// Returns `true` when this entry was removed (`Differ::REMOVED`).
    #[must_use]
    pub const fn is_removed(self) -> bool {
        matches!(self, Self::Removed)
    }

    /// Returns `true` when this entry is a synthetic warning line.
    #[must_use]
    pub const fn is_warning(self) -> bool {
        matches!(self, Self::DiffLineEndWarning | Self::NoLineEndEofWarning)
    }
}

/// A single entry in a raw diff array (`[token, type]` in PHP).
///
/// Returned by [`Differ::diff_to_array`], [`Differ::diff_slices_to_array`],
/// and [`MyersDiff::calculate`], and consumed by [`DiffOutputBuilder::get_diff`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffEntry<T = String> {
    value: T,
    kind: DiffEntryKind,
}

impl<T> DiffEntry<T> {
    /// Creates a new [`DiffEntry`] with `value` and `kind`.
    #[must_use]
    pub const fn new(value: T, kind: DiffEntryKind) -> Self {
        Self { value, kind }
    }

    /// Returns a reference to the token or line content.
    #[must_use]
    pub const fn value(&self) -> &T {
        &self.value
    }

    /// Returns the [`DiffEntryKind`] tag for this entry.
    #[must_use]
    pub const fn kind(&self) -> DiffEntryKind {
        self.kind
    }

    /// Consumes the entry and returns `(value, kind)`.
    #[must_use]
    pub fn into_parts(self) -> (T, DiffEntryKind) {
        (self.value, self.kind)
    }
}

/// Generates line diffs between strings or token slices and formats them with a
/// [`DiffOutputBuilder`].
///
/// Mirrors `SebastianBergmann\Diff\Differ` in PHP.
///
/// ```
/// use laravel_rust_diff_core::{Differ, StrictUnifiedDiffOutputBuilder};
///
/// let differ = Differ::new(StrictUnifiedDiffOutputBuilder::for_files("a.txt", "b.txt"));
/// let out = differ.diff("one\ntwo\n", "one\nthree\n");
/// assert_eq!(
///     out,
///     "--- a.txt\n+++ b.txt\n@@ -1,2 +1,2 @@\n one\n-two\n+three\n"
/// );
/// ```
#[derive(Clone, Debug)]
pub struct Differ<B> {
    output_builder: B,
}

impl<B: DiffOutputBuilder> Differ<B> {
    /// Creates a new [`Differ`] that formats output using `output_builder`.
    ///
    /// Mirrors `SebastianBergmann\Diff\Differ::__construct()`.
    #[must_use]
    pub const fn new(output_builder: B) -> Self {
        Self { output_builder }
    }

    /// Returns a reference to the configured [`DiffOutputBuilder`].
    #[must_use]
    pub const fn output_builder(&self) -> &B {
        &self.output_builder
    }

    /// Computes and formats the diff between two strings.
    ///
    /// Mirrors `SebastianBergmann\Diff\Differ::diff(string $from, string $to)`.
    #[must_use]
    pub fn diff(&self, from: &str, to: &str) -> String {
        let entries = self.diff_to_array(from, to);
        self.output_builder.get_diff(&entries)
    }

    /// Computes and formats the diff between two slices of lines or tokens without
    /// performing line splitting.
    ///
    /// Mirrors `SebastianBergmann\Diff\Differ::diff(array $from, array $to)`.
    #[must_use]
    pub fn diff_slices<S: AsRef<str>>(&self, from: &[S], to: &[S]) -> String {
        let entries = self.diff_slices_to_array(from, to);
        self.output_builder.get_diff(&entries)
    }

    /// Splits `from` and `to` into lines and returns the raw edit script entries.
    ///
    /// Mirrors `SebastianBergmann\Diff\Differ::diffToArray(string $from, string $to)`.
    #[must_use]
    pub fn diff_to_array(&self, from: &str, to: &str) -> Vec<DiffEntry<String>> {
        let from_lines = Self::split_string_by_lines(from);
        let to_lines = Self::split_string_by_lines(to);
        self.diff_slices_to_array(&from_lines, &to_lines)
    }

    /// Computes the raw edit script entries between two slices of lines or tokens.
    ///
    /// Mirrors `SebastianBergmann\Diff\Differ::diffToArray(array $from, array $to)`.
    #[must_use]
    pub fn diff_slices_to_array<S: AsRef<str>>(&self, from: &[S], to: &[S]) -> Vec<DiffEntry<String>> {
        let from_strs: Vec<&str> = from.iter().map(AsRef::as_ref).collect();
        let to_strs: Vec<&str> = to.iter().map(AsRef::as_ref).collect();

        // Trim common prefix and suffix before running Myers, matching Differ::getArrayDiffParted.
        let mut prefix_len = 0;
        let min_len = from_strs.len().min(to_strs.len());
        while prefix_len < min_len && from_strs[prefix_len] == to_strs[prefix_len] {
            prefix_len += 1;
        }

        let mut from_end = from_strs.len();
        let mut to_end = to_strs.len();
        while from_end > prefix_len && to_end > prefix_len && from_strs[from_end - 1] == to_strs[to_end - 1] {
            from_end -= 1;
            to_end -= 1;
        }

        let mut diff = Vec::with_capacity(from_strs.len().max(to_strs.len()) + 1);

        for &token in &from_strs[..prefix_len] {
            diff.push(DiffEntry::new(token.to_owned(), DiffEntryKind::Old));
        }

        let middle =
            MyersDiff::new().calculate(&from_strs[prefix_len..from_end], &to_strs[prefix_len..to_end]);
        for entry in middle {
            let (value, kind) = entry.into_parts();
            diff.push(DiffEntry::new(value.to_owned(), kind));
        }

        for &token in &from_strs[from_end..] {
            diff.push(DiffEntry::new(token.to_owned(), DiffEntryKind::Old));
        }

        if detect_unmatched_line_endings(&diff) {
            diff.insert(
                0,
                DiffEntry::new(
                    DIFF_LINE_END_WARNING_TEXT.to_owned(),
                    DiffEntryKind::DiffLineEndWarning,
                ),
            );
        }

        diff
    }

    /// Splits a string into line tokens matching `Differ::splitStringByLines()` in PHP.
    ///
    /// In `sebastian/diff` 9.0.1, `preg_split('/(.*\R)/', $input, -1, PREG_SPLIT_DELIM_CAPTURE | PREG_SPLIT_NO_EMPTY)`
    /// splits after every `\n` byte (preserving `\n` and `\r\n` terminators) and keeps
    /// any non-empty trailing segment intact, including embedded or trailing `\r`.
    #[must_use]
    pub fn split_string_by_lines(input: &str) -> Vec<&str> {
        if input.is_empty() {
            return Vec::new();
        }
        input.split_inclusive('\n').collect()
    }
}

#[derive(Clone, Copy, Default)]
struct LineBreakSet {
    none: bool,
    lf: bool,
    cr: bool,
    crlf: bool,
}

impl LineBreakSet {
    const fn new_with_empty() -> Self {
        Self {
            none: true,
            lf: false,
            cr: false,
            crlf: false,
        }
    }

    fn insert(&mut self, line: &str) {
        let bytes = line.as_bytes();
        match bytes.last().copied() {
            Some(b'\r') => self.cr = true,
            Some(b'\n') => {
                if bytes.len() >= 2 && bytes[bytes.len() - 2] == b'\r' {
                    self.crlf = true;
                } else {
                    self.lf = true;
                }
            }
            _ => self.none = true,
        }
    }

    const fn count(self) -> usize {
        self.none as usize + self.lf as usize + self.cr as usize + self.crlf as usize
    }

    const fn equals(self, other: Self) -> bool {
        self.none == other.none && self.lf == other.lf && self.cr == other.cr && self.crlf == other.crlf
    }
}

fn detect_unmatched_line_endings(diff: &[DiffEntry<String>]) -> bool {
    let mut old_breaks = LineBreakSet::new_with_empty();
    let mut new_breaks = LineBreakSet::new_with_empty();

    for entry in diff {
        match entry.kind() {
            DiffEntryKind::Old => {
                old_breaks.insert(entry.value());
                new_breaks.insert(entry.value());
            }
            DiffEntryKind::Added => {
                new_breaks.insert(entry.value());
            }
            DiffEntryKind::Removed => {
                old_breaks.insert(entry.value());
            }
            DiffEntryKind::DiffLineEndWarning | DiffEntryKind::NoLineEndEofWarning => {}
        }
    }

    // If either input or output has no line breaks, no warning is raised.
    if new_breaks.count() == 1 || old_breaks.count() == 1 {
        return false;
    }

    !new_breaks.equals(old_breaks)
}
