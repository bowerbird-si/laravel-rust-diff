# Reference

Complete reference for `StrictUnifiedDiffOptions`, `DiffConfig`, environment variables, entry/line codes, and `DiffError` variants.

## `StrictUnifiedDiffOptions`

All fields match `SebastianBergmann\Diff\Output\StrictUnifiedDiffOutputBuilder` defaults in `sebastian/diff` 9.0.1:

| Builder method | PHP option | Type | Default | Constraint |
| --- | --- | --- | --- | --- |
| `with_add_line_numbers` | `addLineNumbers` | `bool` | `true` | `false` renders `@@ @@` |
| `with_collapse_ranges` | `collapseRanges` | `bool` | `true` | `true` omits `,1` on length-1 ranges |
| `with_common_line_threshold` | `commonLineThreshold` | `isize` | `6` | Must be `> 0` |
| `with_context_lines` | `contextLines` | `isize` | `3` | Must be `>= 0` |
| `with_emit_diff_line_end_warning` | `emitDiffLineEndWarning` | `bool` | `false` | Renders `#Warning:` line when `true` |
| `with_emit_no_line_end_eof_warning` | `emitNoLineEndEofWarning` | `bool` | `true` | Emits `\ No newline at end of file` when `true` |
| `with_from_file` | `fromFile` | `Option<String>` | `None` | Required when `header` is `None` |
| `with_from_file_date` | `fromFileDate` | `Option<String>` | `None` | Appended after `\t` when `header` is `None` |
| `with_to_file` | `toFile` | `Option<String>` | `None` | Required when `header` is `None` |
| `with_to_file_date` | `toFileDate` | `Option<String>` | `None` | Appended after `\t` when `header` is `None` |
| `with_header` | `header` | `Option<String>` | `None` | Verbatim header; takes precedence over file fields |

## Laravel `DiffConfig` and environment variables

`DiffServiceProvider` populates `DiffConfig` via `DiffConfig::from_env(&env)`. Absent or unparseable variables fall back to the defaults below (`DIFF_COMMON_LINE_THRESHOLD=0` is ignored so the service always boots with a valid threshold):

A `DiffConfig` with `common_line_threshold = 0` that is set in code or in a config file is not replaced: the provider's `boot` hook rejects it, and `Application::boot` fails with the `DiffError::InvalidConfiguration` message.

| Environment variable | `DiffConfig` field | Default |
| --- | --- | --- |
| `DIFF_FROM_FILE` | `from_file` | `"Original"` |
| `DIFF_TO_FILE` | `to_file` | `"New"` |
| `DIFF_HEADER` | `header` | `None` |
| `DIFF_CONTEXT_LINES` | `context_lines` | `3` |
| `DIFF_COMMON_LINE_THRESHOLD` | `common_line_threshold` | `6` |
| `DIFF_ADD_LINE_NUMBERS` | `add_line_numbers` | `true` |
| `DIFF_COLLAPSE_RANGES` | `collapse_ranges` | `true` |
| `DIFF_EMIT_LINE_END_WARNING` | `emit_diff_line_end_warning` | `false` |
| `DIFF_EMIT_EOF_WARNING` | `emit_no_line_end_eof_warning` | `true` |

## `DiffEntryKind` and `LineType` codes

Both enums expose `as_php_code()` returning the exact integer constants used by `sebastian/diff`:

| Rust variant | PHP constant | Code |
| --- | --- | --- |
| `DiffEntryKind::Old` | `Differ::OLD` | `0` |
| `DiffEntryKind::Added` | `Differ::ADDED` | `1` |
| `DiffEntryKind::Removed` | `Differ::REMOVED` | `2` |
| `DiffEntryKind::DiffLineEndWarning` | `Differ::DIFF_LINE_END_WARNING` | `3` |
| `DiffEntryKind::NoLineEndEofWarning` | `Differ::NO_LINE_END_EOF_WARNING` | `4` |
| `LineType::Added` | `Line::ADDED` | `1` |
| `LineType::Removed` | `Line::REMOVED` | `2` |
| `LineType::Unchanged` | `Line::UNCHANGED` | `3` |

## Error variants (`DiffError`)

`DiffError` is `#[non_exhaustive]` and implements `std::error::Error` and `Display`:

| Variant | Trigger | Display format |
| --- | --- | --- |
| `DiffError::InvalidConfiguration { option, expected, got }` | Missing `fromFile`/`toFile` when `header` is unset, `commonLineThreshold <= 0`, or `contextLines < 0` | `Option "<option>" must be <expected>, got "<got>".` |
