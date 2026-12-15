// Ported from sebastian/diff 9.0.1 (a2df6626c1baf31d5a88674882a3072f151b5a26), BSD-3-Clause.

use crate::differ::{DiffEntry, DiffEntryKind};
use crate::output::DiffOutputBuilder;

/// Builds a loose diff representation containing only added and removed lines
/// (plus line-ending warnings), without hunk headers or context lines.
///
/// Mirrors `SebastianBergmann\Diff\Output\DiffOnlyOutputBuilder` in PHP.
///
/// ```
/// use laravel_rust_diff_core::{DiffOnlyOutputBuilder, Differ};
///
/// let differ = Differ::new(DiffOnlyOutputBuilder::new(""));
/// assert_eq!(differ.diff("alpha\nbeta\n", "alpha\ngamma\n"), "-beta\n+gamma\n");
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiffOnlyOutputBuilder {
    header: String,
}

impl DiffOnlyOutputBuilder {
    /// Default header matching `DiffOnlyOutputBuilder::__construct()` in PHP.
    pub const DEFAULT_HEADER: &'static str = "--- Original\n+++ New\n";

    /// Creates a new [`DiffOnlyOutputBuilder`] with the given `header`.
    ///
    /// Pass `""` to omit the header. If `header` is non-empty and does not end with
    /// `\n`, a trailing `\n` is appended when rendering.
    #[must_use]
    pub fn new(header: impl Into<String>) -> Self {
        Self {
            header: header.into(),
        }
    }

    /// Returns the configured header string.
    #[must_use]
    pub fn header(&self) -> &str {
        &self.header
    }
}

impl Default for DiffOnlyOutputBuilder {
    fn default() -> Self {
        Self::new(Self::DEFAULT_HEADER)
    }
}

impl DiffOutputBuilder for DiffOnlyOutputBuilder {
    fn get_diff(&self, diff: &[DiffEntry<String>]) -> String {
        let mut output = String::new();

        if !self.header.is_empty() {
            output.push_str(&self.header);
            if !self.header.ends_with('\n') {
                output.push('\n');
            }
        }

        for entry in diff {
            match entry.kind() {
                DiffEntryKind::Added => {
                    output.push('+');
                    output.push_str(entry.value());
                }
                DiffEntryKind::Removed => {
                    output.push('-');
                    output.push_str(entry.value());
                }
                DiffEntryKind::DiffLineEndWarning => {
                    output.push(' ');
                    output.push_str(entry.value());
                    continue;
                }
                DiffEntryKind::Old | DiffEntryKind::NoLineEndEofWarning => {
                    continue;
                }
            }

            if !entry.value().ends_with('\n') && !entry.value().ends_with('\r') {
                output.push('\n');
            }
        }

        output
    }
}
