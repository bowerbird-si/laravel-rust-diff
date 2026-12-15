# Cookbook

Complete, compile-checked recipes for common diff generation, formatting, and unified diff parsing tasks.

## Generate a timestamped patch for `git apply`

**Goal:** Produce a strict unified diff with tab-separated file timestamps and explicit `,1` single-line ranges (`collapse_ranges = false`).

```rust
use laravel_rust_diff::{
    DiffError, Differ, StrictUnifiedDiffOptions, StrictUnifiedDiffOutputBuilder,
};

fn build_timestamped_patch(before: &str, after: &str) -> Result<String, DiffError> {
    let options = StrictUnifiedDiffOptions::for_files("a/settings.ini", "b/settings.ini")
        .with_from_file_date("2026-01-15 10:00:00 +0000")
        .with_to_file_date("2026-01-16 12:30:00 +0000")
        .with_collapse_ranges(false)
        .with_context_lines(3);

    let builder = StrictUnifiedDiffOutputBuilder::new(options)?;
    Ok(Differ::new(builder).diff(before, after))
}
```

**How it works:** `StrictUnifiedDiffOutputBuilder::new` validates the options and formats `--- a/settings.ini\t2026-01-15 10:00:00 +0000\n+++ b/settings.ini\t2026-01-16 12:30:00 +0000\n`. If `before` and `after` are identical, `diff` returns an empty string so callers can check `patch.is_empty()` before writing a file.

## Format PHPUnit-style assertion diffs

**Goal:** Render readable diffs with `@@ @@` hunk markers, no line numbers, suppressed EOF markers, and visible line-ending mismatch warnings.

```rust
use laravel_rust_diff::{
    DiffError, Differ, StrictUnifiedDiffOptions, StrictUnifiedDiffOutputBuilder,
};

fn assertion_diff(expected: &str, actual: &str) -> Result<String, DiffError> {
    let options = StrictUnifiedDiffOptions::with_custom_header("--- Expected\n+++ Actual\n")
        .with_add_line_numbers(false)
        .with_emit_diff_line_end_warning(true)
        .with_emit_no_line_end_eof_warning(false);

    let builder = StrictUnifiedDiffOutputBuilder::new(options)?;
    Ok(Differ::new(builder).diff(expected, actual))
}
```

**How it works:** Supplying `with_custom_header` takes precedence over `from_file` and `to_file`. Disabling `emit_no_line_end_eof_warning` keeps single-line assertion output compact while still ensuring every output line terminates with `\n`.

## Implement a custom `DiffOutputBuilder`

**Goal:** Compute line-change statistics (added, removed, unchanged) directly from `Differ` without building a full patch string.

```rust
use laravel_rust_diff::{DiffEntry, DiffEntryKind, DiffOutputBuilder, Differ};

struct SummaryBuilder;

impl DiffOutputBuilder for SummaryBuilder {
    fn get_diff(&self, diff: &[DiffEntry<String>]) -> String {
        let mut added = 0usize;
        let mut removed = 0usize;
        let mut unchanged = 0usize;

        for entry in diff {
            match entry.kind() {
                DiffEntryKind::Added => added += 1,
                DiffEntryKind::Removed => removed += 1,
                DiffEntryKind::Old => unchanged += 1,
                _ => {}
            }
        }

        format!("added={added} removed={removed} unchanged={unchanged}")
    }
}

fn summarize(before: &str, after: &str) -> String {
    Differ::new(SummaryBuilder).diff(before, after)
}
```

**How it works:** `Differ` runs line splitting, prefix/suffix trimming, and `MyersDiff` once, then hands the resulting `&[DiffEntry<String>]` slice to `SummaryBuilder::get_diff`. Because `DiffEntryKind` is `#[non_exhaustive]`, match arms include a wildcard `_ => {}` for forward compatibility.

## Parse a multi-file patch in a Laravel service

**Goal:** Resolve `DiffService` from Laravel's container, parse a multi-file unified diff, and collect per-file addition and removal counts.

```rust
use laravel::Application;
use laravel_rust_diff::{DiffService, DiffServiceProvider};

async fn summarize_patch(patch: &str) -> Vec<(String, usize, usize)> {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(DiffServiceProvider);
        })
        .try_create()
        .expect("application configuration is valid");
    app.boot().await.expect("application boots cleanly");

    let service = app.resolve::<DiffService>().await;
    service
        .parse(patch)
        .into_iter()
        .map(|diff| {
            let mut added = 0usize;
            let mut removed = 0usize;
            for chunk in &diff {
                for line in chunk {
                    if line.is_added() {
                        added += 1;
                    } else if line.is_removed() {
                        removed += 1;
                    }
                }
            }
            (diff.to().to_owned(), added, removed)
        })
        .collect()
}
```

**How it works:** Both `Diff` and `Chunk` implement `IntoIterator` by value and by reference, matching PHP's `IteratorAggregate`. Each parsed file reports its `from()` and `to()` header paths, even when filenames contain spaces or timestamps.
