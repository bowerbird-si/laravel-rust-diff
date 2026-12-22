# Troubleshooting

Diagnose common configuration errors, unexpected diff formatting, and unified diff parsing edge cases.

## `DiffError::InvalidConfiguration` for `fromFile` or `toFile`

**Symptom:** `StrictUnifiedDiffOutputBuilder::new(StrictUnifiedDiffOptions::new())` returns `Err(DiffError::InvalidConfiguration { option: "fromFile", expected: "a string", got: "<null>" })`.

**Cause:** Like `sebastian/diff`, `StrictUnifiedDiffOutputBuilder` requires either an explicit `header` or both `from_file` and `to_file`.

**Fix:** Use `StrictUnifiedDiffOptions::for_files("a.txt", "b.txt")`, `StrictUnifiedDiffOptions::with_custom_header(...)`, or the infallible convenience constructors `StrictUnifiedDiffOutputBuilder::for_files`, `with_header`, or `unified`.

## `DiffError::InvalidConfiguration` for `commonLineThreshold`

**Symptom:** Constructing a builder or `DiffService` returns `InvalidConfiguration` with `option: "commonLineThreshold"`.

**Cause:** `common_line_threshold` must be strictly greater than zero (`>= 1`). Setting it to `0` or a negative integer is rejected.

**Fix:** Pass a positive threshold (the default is `6`). To split hunks on every single unchanged line, set `common_line_threshold = 1` and `context_lines = 0`.

## `StrictUnifiedDiffOutputBuilder` returns an empty string

**Symptom:** `differ.diff(a, b)` returns `""` with no `---`/`+++` headers.

**Cause:** When `a` and `b` have no differences (or the entry slice is empty), `StrictUnifiedDiffOutputBuilder` returns `""`, matching `diff -u` and `sebastian/diff` 9.0.1.

**Fix:** Check `patch.is_empty()` to detect unchanged inputs. If you always want a header printed even when nothing changed, use `DiffOnlyOutputBuilder`.

## Why `\ No newline at end of file` appears or disappears

**Symptom:** A trailing line ending in `\r` (without `\n`) emits `\ No newline at end of file`, or a file missing a trailing `\n` does not show the marker when `context_lines` cuts off exactly at the last line.

**Cause:** `StrictUnifiedDiffOutputBuilder` checks strictly for a trailing `\n` byte (not `\r`), matching PHP. When `emit_no_line_end_eof_warning` is `false`, the marker text is suppressed and replaced with `\n`.

**Fix:** Normalize line endings before diffing if you do not want CR-only lines flagged, or set `.with_emit_no_line_end_eof_warning(false)` when formatting non-file comparisons.

## Embedded `\r` inside a line is not split

**Symptom:** Diffing `"A\nB\n"` against `"A\rB\n"` treats `"A\rB\n"` as a single line rather than two lines `"A\r"` and `"B\n"`.

**Cause:** This matches `sebastian/diff` 9.0.1's `Differ::splitStringByLines()`, where PHP's `preg_split('/(.*\R)/', ...)` only breaks on `\n` bytes.

**Fix:** If you need classic Mac `\r`-delimited lines split separately, pre-split your strings into a `Vec<&str>` and pass them to `Differ::diff_slices`.

## `Parser::parse` omits a trailing file header with no hunks

**Symptom:** Parsing `"--- a/empty.txt\n+++ b/empty.txt\n"` returns an empty `Vec`.

**Cause:** In `sebastian/diff` 9.0.1, the final file diff at EOF is emitted only when at least one line was collected after its `---`/`+++` header pair.

**Fix:** Ensure empty-change file headers are followed by a hunk header if you expect a `Diff` entry at EOF.

## Slow diffs on large, completely disjoint inputs

**Symptom:** Diffing two very large inputs that share almost no lines takes noticeable CPU time.

**Cause:** Myers' linear-space algorithm runs in `O((N + M) · D)` time, where `D` is the edit distance (quadratic when `N` and `M` share nothing). Like PHP's `sebastian/diff`, `Differ` imposes no built-in input limit.

**Fix:** Bound input byte length or line count before calling `Differ::diff` when diffing untrusted or very large files.
