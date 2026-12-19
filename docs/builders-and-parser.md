# Builders and parser

Learn how `MyersDiff`, `Differ`, the unified and diff-only output builders, custom formatters, and the unified diff `Parser` work together.

## Myers line diff engine

`MyersDiff` implements Eugene W. Myers' linear-space O((N + M) * D) algorithm with O(N + M) memory usage. It trims shared prefixes and suffixes, locates middle snakes bidirectionally, and normalizes every contiguous run of changes so removed items always precede added items.

Use `MyersDiff::calculate` directly when you want a minimal edit script over any `PartialEq + Clone` slice without string formatting:

```rust
use laravel_rust_diff::{DiffEntryKind, MyersDiff};

let script = MyersDiff::new().calculate(&["alpha", "beta", "gamma"], &["alpha", "delta", "gamma"]);
assert_eq!(script.len(), 4);
assert_eq!(script[1].kind(), DiffEntryKind::Removed);
assert_eq!(script[2].kind(), DiffEntryKind::Added);
```

## `Differ`

`Differ<B>` wraps any `B: DiffOutputBuilder` and exposes four operations:

- `diff(&str, &str) -> String`: splits strings into line tokens (preserving line endings), trims common prefix/suffix, runs `MyersDiff`, detects line-ending mismatches, and formats the result with `B`.
- `diff_slices(&[S], &[S]) -> String`: diffs pre-split token slices without splitting on newlines.
- `diff_to_array(&str, &str) -> Vec<DiffEntry<String>>`: returns the raw edit script entries (`Old`, `Added`, `Removed`, and optional leading `DiffLineEndWarning`).
- `diff_slices_to_array(&[S], &[S]) -> Vec<DiffEntry<String>>`: returns raw entries for pre-split slices.

### Line splitting and line-ending warnings

`Differ::split_string_by_lines` matches `sebastian/diff` 9.0.1's `preg_split('/(.*\R)/', ...)` behaviour in PHP: it splits after every `\n` byte (preserving `\n` and `\r\n` terminators) and keeps any non-empty trailing segment intact, including embedded or trailing `\r`.

When both inputs contain at least one line ending (`\n`, `\r\n`, or `\r`) and their sets of line endings differ, `Differ` prepends a `DiffEntryKind::DiffLineEndWarning` entry with text `#Warning: Strings contain different line endings!\n`. Single-line inputs with no line breaks never trigger the warning.

## `StrictUnifiedDiffOutputBuilder`

`StrictUnifiedDiffOutputBuilder` produces standard unified diff hunks compatible with `patch` and `git apply`, as well as PHPUnit-style diffs when configured with `add_line_numbers = false`.

- Returns `""` (an empty string) when inputs are identical or the diff entry slice is empty.
- Splits hunks when the run of unchanged lines reaches `max(common_line_threshold, context_lines)`.
- Emits `\ No newline at end of file` markers when a trailing line lacks `\n` (unless `emit_no_line_end_eof_warning = false`).
- Suppresses `#Warning: Strings contain different line endings!` by default to keep strict patch compatibility; enable `emit_diff_line_end_warning = true` to include it.
- Stateless and `Send + Sync`: reuse a single builder or `Differ` safely across concurrent calls.

Convenience constructors:

- `StrictUnifiedDiffOutputBuilder::for_files(from, to)`: strict defaults with `--- from` and `+++ to` headers.
- `StrictUnifiedDiffOutputBuilder::with_header(header)`: strict defaults with a verbatim header (pass `""` to omit headers).
- `StrictUnifiedDiffOutputBuilder::unified()`: PHPUnit-style defaults (`--- Original\n+++ New\n`, `@@ @@` without line numbers, line-ending warnings enabled).
- `StrictUnifiedDiffOutputBuilder::new(options)`: full validation of `StrictUnifiedDiffOptions`, returning `Result<Self, DiffError>`.

## `DiffOnlyOutputBuilder`

`DiffOnlyOutputBuilder` emits only the optional header, removed `-` lines, added `+` lines, and line-ending warnings. Context lines and hunk headers are omitted. Unlike `StrictUnifiedDiffOutputBuilder`, a non-empty header is still emitted even when inputs are identical, matching PHP.

## Custom output builders

Implement `DiffOutputBuilder` to render raw `DiffEntry<String>` slices into any format (HTML, ANSI color, JSON, or summary statistics). Both `&B` and `Box<B>` implement `DiffOutputBuilder`, so you can share references or dynamic trait objects with `Differ`.

## Unified diff `Parser`

`Parser::new().parse(patch)` parses unified diff text (including `git diff` output) into `Vec<Diff>`:

- `Diff`: `from()`, `to()`, `chunks()`, `set_chunks()`, and `IntoIterator` over `Chunk`.
- `Chunk`: `start()`, `start_range()`, `end()`, `end_range()`, `lines()`, `set_lines()`, and `IntoIterator` over `Line`.
- `Line`: `content()`, `line_type()` (`LineType::Added`, `LineType::Removed`, `LineType::Unchanged`), and predicates `is_added()`, `is_removed()`, `is_unchanged()`.

`Parser` tracks the remaining original and target line counts declared by each `@@ -start,range +end,range @@` header. While a hunk is active, content lines that happen to start with `---`, `+++`, or `diff --git` are kept as hunk lines rather than starting a new file diff. If a hunk ends early and a non-hunk line appears, the parser resets line tracking and continues with the next file.

A file name runs from after `---` or `+++` and its whitespace (and an optional opening quote) to the first tab, quote or line break, so timestamps after a tab are not part of it. NEL (U+0085) ends a name too. Other characters are never split: PHP's byte-oriented parser cuts a name at the byte `0x85`, which also occurs inside characters such as `內`, and returns invalid UTF-8 there. Line numbers in hunk headers that exceed PHP's integer range read as `isize::MAX`, as PHP clamps them.
