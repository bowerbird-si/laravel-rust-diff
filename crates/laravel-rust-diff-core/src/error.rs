// Ported from sebastian/diff 9.0.1 (a2df6626c1baf31d5a88674882a3072f151b5a26), BSD-3-Clause.

use std::fmt;

/// Errors returned when configuring diff output builders.
///
/// Mirrors `SebastianBergmann\Diff\Exception` and
/// `SebastianBergmann\Diff\ConfigurationException` in PHP.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum DiffError {
    /// An output builder option failed validation.
    ///
    /// Mirrors `SebastianBergmann\Diff\ConfigurationException`.
    InvalidConfiguration {
        /// Option name (for example `"fromFile"` or `"commonLineThreshold"`).
        option: &'static str,
        /// Human-readable description of the expected value.
        expected: &'static str,
        /// Formatted representation of the invalid value that was provided.
        got: String,
    },
}

impl DiffError {
    /// Creates an [`DiffError::InvalidConfiguration`] matching PHP's
    /// `ConfigurationException` message format.
    #[must_use]
    pub fn invalid_configuration(
        option: &'static str,
        expected: &'static str,
        got: impl Into<String>,
    ) -> Self {
        Self::InvalidConfiguration {
            option,
            expected,
            got: got.into(),
        }
    }
}

impl fmt::Display for DiffError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfiguration {
                option,
                expected,
                got,
            } => write!(f, "Option \"{option}\" must be {expected}, got \"{got}\"."),
        }
    }
}

impl std::error::Error for DiffError {}
