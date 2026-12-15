// Ported from sebastian/diff 9.0.1 (a2df6626c1baf31d5a88674882a3072f151b5a26), BSD-3-Clause.

//! Diff output builders and the [`DiffOutputBuilder`] trait.
//!
//! Mirrors the `SebastianBergmann\Diff\Output` namespace in PHP.

mod diff_only;
mod strict_unified;

pub use diff_only::DiffOnlyOutputBuilder;
pub use strict_unified::{StrictUnifiedDiffOptions, StrictUnifiedDiffOutputBuilder};

use crate::differ::DiffEntry;

/// Formats a raw edit script produced by [`crate::Differ`] into a string.
///
/// Mirrors `SebastianBergmann\Diff\Output\DiffOutputBuilderInterface` in PHP.
pub trait DiffOutputBuilder {
    /// Renders `diff` entries into a formatted diff string.
    ///
    /// Mirrors `DiffOutputBuilderInterface::getDiff()`.
    fn get_diff(&self, diff: &[DiffEntry<String>]) -> String;
}

impl<B: DiffOutputBuilder + ?Sized> DiffOutputBuilder for &B {
    fn get_diff(&self, diff: &[DiffEntry<String>]) -> String {
        (**self).get_diff(diff)
    }
}

impl<B: DiffOutputBuilder + ?Sized> DiffOutputBuilder for Box<B> {
    fn get_diff(&self, diff: &[DiffEntry<String>]) -> String {
        (**self).get_diff(diff)
    }
}
