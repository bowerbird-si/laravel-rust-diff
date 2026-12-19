# Migrating from PHP

Side-by-side guide for translating `sebastian/diff` 9.0.1 PHP code to `laravel-rust-diff`, including upstream 9.0 changes and deliberate differences.

## Before and after

PHP (`sebastian/diff` 9.0.1):

```php
<?php declare(strict_types=1);

use SebastianBergmann\Diff\Differ;
use SebastianBergmann\Diff\Output\StrictUnifiedDiffOutputBuilder;
use SebastianBergmann\Diff\Parser;

$builder = new StrictUnifiedDiffOutputBuilder([
    'fromFile' => 'old.txt',
    'toFile' => 'new.txt',
    'contextLines' => 2,
]);
$differ = new Differ($builder);
$patch = $differ->diff("a\nb\nc\n", "a\nx\nc\n");

$diffs = (new Parser())->parse($patch);
```

Rust (`laravel-rust-diff`):

```rust
use laravel_rust_diff::{
    DiffError, Differ, Parser, StrictUnifiedDiffOptions, StrictUnifiedDiffOutputBuilder,
};

fn diff_and_parse() -> Result<(), DiffError> {
    let options = StrictUnifiedDiffOptions::for_files("old.txt", "new.txt")
        .with_context_lines(2);
    let builder = StrictUnifiedDiffOutputBuilder::new(options)?;
    let differ = Differ::new(builder);
    let patch = differ.diff("a\nb\nc\n", "a\nx\nc\n");

    let diffs = Parser::new().parse(&patch);
    assert_eq!(diffs.len(), 1);
    Ok(())
}
```

## API mapping

| PHP (`sebastian/diff` 9.0.1) | Rust (`laravel-rust-diff`) |
| --- | --- |
| `Differ::__construct($builder)` | `Differ::new(builder)` |
| `Differ::diff(string, string)` | `Differ::diff(&str, &str)` |
| `Differ::diff(array, array)` | `Differ::diff_slices(&[S], &[S])` |
| `Differ::diffToArray(string, string)` | `Differ::diff_to_array(&str, &str)` |
| `Differ::diffToArray(array, array)` | `Differ::diff_slices_to_array(&[S], &[S])` |
| `Differ::OLD` / `ADDED` / `REMOVED` / `DIFF_LINE_END_WARNING` / `NO_LINE_END_EOF_WARNING` | `DiffEntryKind::Old` / `Added` / `Removed` / `DiffLineEndWarning` / `NoLineEndEofWarning` |
| `MyersDiff::calculate($from, $to)` | `MyersDiff::new().calculate(&from, &to)` |
| `DiffOutputBuilderInterface` | `DiffOutputBuilder` trait |
| `StrictUnifiedDiffOutputBuilder` | `StrictUnifiedDiffOutputBuilder` + `StrictUnifiedDiffOptions` |
| `DiffOnlyOutputBuilder` | `DiffOnlyOutputBuilder` |
| `Parser::parse($string)` | `Parser::new().parse(&str)` |
| `Diff` (`from`, `to`, `chunks`, `setChunks`, `getIterator`) | `Diff` (`from`, `to`, `chunks`, `set_chunks`, `IntoIterator`) |
| `Chunk` (`start`, `startRange`, `end`, `endRange`, `lines`, `setLines`, `getIterator`) | `Chunk` (`start`, `start_range`, `end`, `end_range`, `lines`, `set_lines`, `IntoIterator`) |
| `Line` (`content`, `type`, `isAdded`, `isRemoved`, `isUnchanged`) | `Line` (`content`, `line_type`, `is_added`, `is_removed`, `is_unchanged`) |
| `ConfigurationException` | `DiffError::InvalidConfiguration` |

## Notes for users coming from `sebastian/diff` 5.x–8.x

Upstream `sebastian/diff` 9.0.0 removed `UnifiedDiffOutputBuilder`, `AbstractChunkOutputBuilder`, `LongestCommonSubsequenceCalculator`, `TimeEfficientLongestCommonSubsequenceCalculator`, and `MemoryEfficientLongestCommonSubsequenceCalculator`:

- Replace `UnifiedDiffOutputBuilder` with `StrictUnifiedDiffOutputBuilder::unified()` (or `StrictUnifiedDiffOptions` with `with_add_line_numbers(false)` and `with_emit_diff_line_end_warning(true)`).
- Replace either legacy LCS calculator with `MyersDiff`, which is both O((N + M) * D) time and O(N + M) space.

## Deliberate differences

- **Associative PHP array keys (`differ.associative_array_keys`):** PHP's `Differ::diffToArray()` checks both array key and value when trimming a common prefix on associative arrays (`array<int|string, int|string>`). Rust slices (`&[S]`) are positionally indexed without string keys, so `Differ::diff_slices()` and `Differ::diff_slices_to_array()` trim matching prefixes and suffixes positionally by value. If you need to diff non-string sequences such as integers or custom structs, call `MyersDiff::new().calculate(&from, &to)` directly on any `T: PartialEq + Clone`.
- **File names with non-ASCII characters (`parser.file_name_text`):** PHP's `Parser` matches bytes and ends a `---` or `+++` file name at the byte `0x85`. That byte is the NEL character, and it also occurs inside other characters, such as `內` (U+5167): 3% of the CJK ideographs contain it. PHP cuts such a name inside the character, so `Diff::from()` and `Diff::to()` return invalid UTF-8. This port reads text: the same header lines match, NEL ends a name, and every other character stays whole. A name that PHP reduces to lead bytes, as in `--- \u{85}file`, is empty here.
