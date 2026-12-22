# 0001: Parsed file names are UTF-8 text

## Context

`sebastian/diff` 9.0.1 parses `---` and `+++` file header lines with a byte-oriented regular expression that stops at `\x85` (Next Line in Latin-1). In UTF-8 text, the byte `0x85` appears as a continuation byte inside roughly 3% of CJK ideographs (for example `內`, encoded as `E5 85 A7`). Matching `0x85` at the byte level splits a multi-byte UTF-8 character in half and yields invalid UTF-8.

## Decision

`Parser::parse` operates on Rust `&str` (UTF-8) text and stops file names (both quoted and unquoted) at the first horizontal tab, quote, line break (`\r`/`\n`), vertical tab (`\x0b`), form feed (`\x0c`), or Unicode Next Line scalar (`U+0085`). It never splits mid-character on raw byte `0x85`. `Diff::from()` and `Diff::to()` always return valid UTF-8 strings.

## Consequences

- `parser.file_name_text` is recorded as `diverged` in `parity.toml`, pinned by `crates/laravel-rust-diff-core/tests/unit.rs::parser_file_names_are_text`.
- CJK and other multi-byte UTF-8 paths containing continuation byte `0x85` parse cleanly without corruption or panics.
- If an upstream `sebastian/diff` release switches its regex to Unicode-aware matching, we can re-pin and move `parser.file_name_text` to `covered`.
