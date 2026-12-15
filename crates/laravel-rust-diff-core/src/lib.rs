//! Rust port of `sebastian/diff` 9.0.1: framework-free Myers line diff, unified and
//! diff-only output builders, and unified diff parser.
//!
//! Community package, not affiliated with Laravel.
//!
//! Ported from `sebastian/diff` 9.0.1 (`a2df6626c1baf31d5a88674882a3072f151b5a26`),
//! licensed under BSD-3-Clause.
//!
//! # Quick example
//!
//! ```
//! use laravel_rust_diff_core::{Differ, Parser, StrictUnifiedDiffOutputBuilder};
//!
//! let builder = StrictUnifiedDiffOutputBuilder::for_files("old.txt", "new.txt");
//! let differ = Differ::new(builder);
//! let patch = differ.diff("alpha\nbeta\n", "alpha\ngamma\n");
//! assert!(patch.contains("-beta\n+gamma\n"));
//!
//! let parsed = Parser::new().parse(&patch);
//! assert_eq!(parsed.len(), 1);
//! assert_eq!(parsed[0].from(), "old.txt");
//! assert_eq!(parsed[0].to(), "new.txt");
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod differ;
mod error;
mod model;
mod myers;
pub mod output;
mod parser;

pub use differ::{
    DIFF_LINE_END_WARNING_TEXT, DiffEntry, DiffEntryKind, Differ, NO_LINE_END_EOF_WARNING_TEXT,
};
pub use error::DiffError;
pub use model::{Chunk, Diff, Line, LineType};
pub use myers::MyersDiff;
pub use output::{
    DiffOnlyOutputBuilder, DiffOutputBuilder, StrictUnifiedDiffOptions, StrictUnifiedDiffOutputBuilder,
};
pub use parser::Parser;
