//! Rust port of `sebastian/diff` 9.0.1: Myers line diff, unified and diff-only output
//! builders, and unified diff parser for Laravel for Rust applications.
//!
//! Community package, not affiliated with Laravel.
//!
//! All framework-free types from [`laravel_rust_diff_core`] are re-exported at the crate
//! root. Register [`DiffServiceProvider`] to bind [`DiffConfig`] and a shared
//! [`DiffService`] in the Laravel container.
//!
//! ```
//! use laravel_rust_diff::{Differ, Parser, StrictUnifiedDiffOutputBuilder};
//!
//! let differ = Differ::new(StrictUnifiedDiffOutputBuilder::for_files("old.txt", "new.txt"));
//! let patch = differ.diff("alpha\nbeta\n", "alpha\ngamma\n");
//! let parsed = Parser::new().parse(&patch);
//!
//! assert_eq!(parsed.len(), 1);
//! assert_eq!(parsed[0].chunks().len(), 1);
//! ```

#![forbid(unsafe_code)]
#![deny(missing_docs)]

use laravel::{
    config::{Config as LaravelConfig, Env},
    container::{Container, Registrar},
    foundation::ServiceProvider,
};

pub use laravel_rust_diff_core::*;

/// Laravel application settings for unified diff generation.
///
/// Mirrors configuring `SebastianBergmann\Diff\Output\StrictUnifiedDiffOutputBuilder`
/// in PHP, with sensible defaults (`Original` -> `New`, 3 context lines, common-line
/// threshold 6, line numbers enabled, range collapsing enabled).
///
/// ```
/// use laravel_rust_diff::DiffConfig;
///
/// let config = DiffConfig::default()
///     .with_from_file("a/config.toml")
///     .with_to_file("b/config.toml")
///     .with_context_lines(2);
///
/// assert_eq!(config.context_lines, 2);
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DiffConfig {
    /// Default original filename header (`fromFile`).
    pub from_file: String,
    /// Optional timestamp appended after `from_file` (`fromFileDate`).
    pub from_file_date: Option<String>,
    /// Default target filename header (`toFile`).
    pub to_file: String,
    /// Optional timestamp appended after `to_file` (`toFileDate`).
    pub to_file_date: Option<String>,
    /// Optional verbatim header taking precedence over `from_file`/`to_file` (`header`).
    pub header: Option<String>,
    /// Whether hunk headers include line numbers (`addLineNumbers`).
    pub add_line_numbers: bool,
    /// Whether single-line ranges omit `,1` (`collapseRanges`).
    pub collapse_ranges: bool,
    /// Number of unchanged lines required to split hunks (`commonLineThreshold`).
    pub common_line_threshold: usize,
    /// Number of surrounding context lines per hunk (`contextLines`).
    pub context_lines: usize,
    /// Whether mismatched line-ending warnings are rendered (`emitDiffLineEndWarning`).
    pub emit_diff_line_end_warning: bool,
    /// Whether `\ No newline at end of file` markers are rendered (`emitNoLineEndEofWarning`).
    pub emit_no_line_end_eof_warning: bool,
}

impl Default for DiffConfig {
    fn default() -> Self {
        Self {
            from_file: "Original".to_owned(),
            from_file_date: None,
            to_file: "New".to_owned(),
            to_file_date: None,
            header: None,
            add_line_numbers: true,
            collapse_ranges: true,
            common_line_threshold: 6,
            context_lines: 3,
            emit_diff_line_end_warning: false,
            emit_no_line_end_eof_warning: true,
        }
    }
}

impl DiffConfig {
    /// Reads optional diff settings from the Laravel [`Env`], falling back to defaults
    /// when variables are absent or invalid.
    ///
    /// Recognised variables:
    /// - `DIFF_FROM_FILE`
    /// - `DIFF_TO_FILE`
    /// - `DIFF_HEADER`
    /// - `DIFF_CONTEXT_LINES`
    /// - `DIFF_COMMON_LINE_THRESHOLD`
    /// - `DIFF_ADD_LINE_NUMBERS` (`true` / `false`)
    /// - `DIFF_COLLAPSE_RANGES` (`true` / `false`)
    /// - `DIFF_EMIT_LINE_END_WARNING` (`true` / `false`)
    /// - `DIFF_EMIT_EOF_WARNING` (`true` / `false`)
    #[must_use]
    pub fn from_env(env: &Env) -> Self {
        let mut cfg = Self::default();
        if let Some(v) = env.get::<String>("DIFF_FROM_FILE") {
            cfg.from_file = v;
        }
        if let Some(v) = env.get::<String>("DIFF_TO_FILE") {
            cfg.to_file = v;
        }
        if let Some(v) = env.get::<String>("DIFF_HEADER") {
            cfg.header = Some(v);
        }
        if let Some(v) = env.get::<usize>("DIFF_CONTEXT_LINES") {
            cfg.context_lines = v;
        }
        if let Some(v) = env.get::<usize>("DIFF_COMMON_LINE_THRESHOLD")
            && v > 0
        {
            cfg.common_line_threshold = v;
        }
        if let Some(v) = env.get::<bool>("DIFF_ADD_LINE_NUMBERS") {
            cfg.add_line_numbers = v;
        }
        if let Some(v) = env.get::<bool>("DIFF_COLLAPSE_RANGES") {
            cfg.collapse_ranges = v;
        }
        if let Some(v) = env.get::<bool>("DIFF_EMIT_LINE_END_WARNING") {
            cfg.emit_diff_line_end_warning = v;
        }
        if let Some(v) = env.get::<bool>("DIFF_EMIT_EOF_WARNING") {
            cfg.emit_no_line_end_eof_warning = v;
        }
        cfg
    }

    /// Sets the default original filename header.
    #[must_use]
    pub fn with_from_file(mut self, from_file: impl Into<String>) -> Self {
        self.from_file = from_file.into();
        self
    }

    /// Sets the optional original file timestamp.
    #[must_use]
    pub fn with_from_file_date(mut self, date: impl Into<String>) -> Self {
        self.from_file_date = Some(date.into());
        self
    }

    /// Sets the default target filename header.
    #[must_use]
    pub fn with_to_file(mut self, to_file: impl Into<String>) -> Self {
        self.to_file = to_file.into();
        self
    }

    /// Sets the optional target file timestamp.
    #[must_use]
    pub fn with_to_file_date(mut self, date: impl Into<String>) -> Self {
        self.to_file_date = Some(date.into());
        self
    }

    /// Sets a custom verbatim header.
    #[must_use]
    pub fn with_header(mut self, header: impl Into<String>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// Enables or disables line numbers in hunk headers.
    #[must_use]
    pub const fn with_add_line_numbers(mut self, enabled: bool) -> Self {
        self.add_line_numbers = enabled;
        self
    }

    /// Enables or disables omitting `,1` on single-line ranges.
    #[must_use]
    pub const fn with_collapse_ranges(mut self, enabled: bool) -> Self {
        self.collapse_ranges = enabled;
        self
    }

    /// Sets the common-line threshold for splitting hunks.
    #[must_use]
    pub const fn with_common_line_threshold(mut self, threshold: usize) -> Self {
        self.common_line_threshold = threshold;
        self
    }

    /// Sets the number of context lines around changes.
    #[must_use]
    pub const fn with_context_lines(mut self, lines: usize) -> Self {
        self.context_lines = lines;
        self
    }

    /// Enables or disables rendering `#Warning: Strings contain different line endings!`.
    #[must_use]
    pub const fn with_emit_diff_line_end_warning(mut self, enabled: bool) -> Self {
        self.emit_diff_line_end_warning = enabled;
        self
    }

    /// Enables or disables rendering `\ No newline at end of file`.
    #[must_use]
    pub const fn with_emit_no_line_end_eof_warning(mut self, enabled: bool) -> Self {
        self.emit_no_line_end_eof_warning = enabled;
        self
    }

    /// Converts this configuration into core [`StrictUnifiedDiffOptions`].
    #[must_use]
    pub fn to_options(&self) -> StrictUnifiedDiffOptions {
        let mut opts = StrictUnifiedDiffOptions::for_files(&self.from_file, &self.to_file)
            .with_add_line_numbers(self.add_line_numbers)
            .with_collapse_ranges(self.collapse_ranges)
            .with_common_line_threshold(isize::try_from(self.common_line_threshold).unwrap_or(isize::MAX))
            .with_context_lines(isize::try_from(self.context_lines).unwrap_or(isize::MAX))
            .with_emit_diff_line_end_warning(self.emit_diff_line_end_warning)
            .with_emit_no_line_end_eof_warning(self.emit_no_line_end_eof_warning);

        if let Some(ref date) = self.from_file_date {
            opts = opts.with_from_file_date(date);
        }
        if let Some(ref date) = self.to_file_date {
            opts = opts.with_to_file_date(date);
        }
        if let Some(ref header) = self.header {
            opts = opts.with_header(header);
        }

        opts
    }

    /// Validates this configuration and constructs a [`StrictUnifiedDiffOutputBuilder`].
    ///
    /// # Errors
    ///
    /// Returns [`DiffError::InvalidConfiguration`] if `common_line_threshold == 0`.
    pub fn build_output_builder(&self) -> Result<StrictUnifiedDiffOutputBuilder, DiffError> {
        StrictUnifiedDiffOutputBuilder::new(self.to_options())
    }
}

/// Thread-safe, container-managed diffing and unified diff parsing service.
///
/// Construct directly with [`DiffService::new`] or [`DiffService::default`], or resolve
/// from Laravel's service container after registering [`DiffServiceProvider`].
#[derive(Clone, Debug)]
pub struct DiffService {
    config: DiffConfig,
    builder: StrictUnifiedDiffOutputBuilder,
}

impl Default for DiffService {
    fn default() -> Self {
        let config = DiffConfig::default();
        let builder = StrictUnifiedDiffOutputBuilder::for_files(&config.from_file, &config.to_file);
        Self { config, builder }
    }
}

impl DiffService {
    /// Creates a new [`DiffService`] validated against `config`.
    ///
    /// # Errors
    ///
    /// Returns [`DiffError::InvalidConfiguration`] when `config.common_line_threshold == 0`.
    pub fn new(config: DiffConfig) -> Result<Self, DiffError> {
        let builder = config.build_output_builder()?;
        Ok(Self { config, builder })
    }

    /// Returns the active [`DiffConfig`].
    #[must_use]
    pub const fn config(&self) -> &DiffConfig {
        &self.config
    }

    /// Generates a unified diff between two strings using the configured defaults.
    ///
    /// Mirrors `SebastianBergmann\Diff\Differ::diff(string, string)`.
    #[must_use]
    pub fn diff(&self, from: &str, to: &str) -> String {
        Differ::new(&self.builder).diff(from, to)
    }

    /// Generates a unified diff between two line slices without line splitting.
    ///
    /// Mirrors `SebastianBergmann\Diff\Differ::diff(array, array)`.
    #[must_use]
    pub fn diff_slices<S: AsRef<str>>(&self, from: &[S], to: &[S]) -> String {
        Differ::new(&self.builder).diff_slices(from, to)
    }

    /// Generates a unified diff with explicit `from_file` and `to_file` headers while
    /// reusing this service's context, threshold, and warning settings.
    #[must_use]
    pub fn diff_files(&self, from_file: &str, from: &str, to_file: &str, to: &str) -> String {
        let mut cfg = self.config.clone();
        cfg.from_file = from_file.to_owned();
        cfg.to_file = to_file.to_owned();
        cfg.header = None;

        let builder = cfg
            .build_output_builder()
            .unwrap_or_else(|_| StrictUnifiedDiffOutputBuilder::for_files(from_file, to_file));
        Differ::new(builder).diff(from, to)
    }

    /// Generates a diff-only string containing only changed `+`/`-` lines (no header or
    /// context lines).
    ///
    /// Mirrors `Differ` with `DiffOnlyOutputBuilder('')`.
    #[must_use]
    pub fn diff_only(&self, from: &str, to: &str) -> String {
        Differ::new(DiffOnlyOutputBuilder::new("")).diff(from, to)
    }

    /// Computes raw [`DiffEntry`] values for two strings.
    ///
    /// Mirrors `SebastianBergmann\Diff\Differ::diffToArray()`.
    #[must_use]
    pub fn diff_to_array(&self, from: &str, to: &str) -> Vec<DiffEntry<String>> {
        Differ::new(&self.builder).diff_to_array(from, to)
    }

    /// Parses a unified diff string into structured [`Diff`] objects.
    ///
    /// Mirrors `SebastianBergmann\Diff\Parser::parse()`.
    #[must_use]
    pub fn parse(&self, unified_diff: &str) -> Vec<Diff> {
        Parser::new().parse(unified_diff)
    }
}

/// Registers [`DiffConfig`] and a shared [`DiffService`] in Laravel's service container.
///
/// The service is built from the config when it is first resolved. A [`DiffConfig`] that
/// [`DiffService::new`] rejects, such as a `common_line_threshold` of zero, fails that
/// resolution. The provider's `boot` hook resolves the service, so the application does not
/// boot with an invalid configuration.
///
/// ```
/// use laravel::Application;
/// use laravel_rust_diff::{DiffConfig, DiffServiceProvider};
///
/// let _app = Application::configure()
///     .with_providers(|providers| {
///         providers.add(DiffServiceProvider);
///     })
///     .with_config(|config, _| {
///         config.set(DiffConfig::default().with_context_lines(2));
///     });
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct DiffServiceProvider;

impl ServiceProvider for DiffServiceProvider {
    fn config(&self, config: &mut LaravelConfig, env: &Env) {
        config.set(DiffConfig::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.singleton(|app: Container| async move {
            DiffService::new(app.config().section::<DiffConfig>().clone())
                .map_err(|error| laravel::abort_with(500, error.to_string()))
        });
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        app.resolve::<DiffService>().await?;
        Ok(())
    }
}

/// Returns the version of the `laravel-rust-diff` crate.
///
/// ```
/// assert_eq!(laravel_rust_diff::version(), env!("CARGO_PKG_VERSION"));
/// ```
#[must_use]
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
