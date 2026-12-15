//! Rust port of sebastian/diff: myers line diff, unified and diff-only output builders, and unified diff parser.
//!
//! Upstream: <https://github.com/sebastianbergmann/diff>
//!
//! ```
//! assert_eq!(laravel_rust_diff::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!laravel_rust_diff::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
