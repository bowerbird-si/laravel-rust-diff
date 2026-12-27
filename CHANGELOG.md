# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.3.0] - 2026-12-27

Requires `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `laravel-rust` 0.7 (was 0.5).

### Migration from 0.2
Update both dependencies if you use the Laravel adapter.
Before:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-diff = "0.2"
```

After:

```toml
[dependencies]
laravel-rust = "0.7"
laravel-rust-diff = "0.3"
```

If you use only `laravel-rust-diff-core`, update it to `"0.3"`. The core crate remains independent of Laravel.

## [0.2.0] - 2026-12-23

Requires `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `laravel-rust` 0.5 (was 0.4).

### Migration from 0.1

Update both dependencies if you use the Laravel adapter.

Before:

```toml
[dependencies]
laravel-rust = "0.4"
laravel-rust-diff = "0.1"
```

After:

```toml
[dependencies]
laravel-rust = "0.5"
laravel-rust-diff = "0.2"
```

If you use only `laravel-rust-diff-core`, update it to `"0.2"`. The core crate remains independent of Laravel.

## [0.1.1] - 2026-12-22

### Changed

- Borrow `DiffEntry` slices in `StrictUnifiedDiffOutputBuilder::write_diff_hunks` by tracking the up-to-two synthetic EOF marker insertion indices instead of cloning the full entry vector (closes #6).
- Reuse forward/backward diagonal buffers across sub-problems in `MyersDiff::calculate` / `find_middle_snake`.
- Added `cargo fuzz` targets (`parse_unified`, `diff_and_parse`), recorded the UTF-8 file-name parsing decision in `design/decisions/0001-file-names-as-utf8-text.md`, documented Myers `O((N + M) · D)` complexity in `docs/troubleshooting.md`, and clamped expected parser chunk numbers in conformance tests for 32-bit portability.
- Upgraded the package kit to v0.3.31 and added community support links (`SUPPORT.md` and README badge).

## [0.1.0] - 2026-12-19

### Added

- Framework-free `laravel-rust-diff-core` crate porting `sebastian/diff` 9.0.1: `MyersDiff` linear-space algorithm, `Differ`, `StrictUnifiedDiffOutputBuilder`, `StrictUnifiedDiffOptions`, `DiffOnlyOutputBuilder`, custom `DiffOutputBuilder` trait, and the unified diff `Parser` into `Diff`, `Chunk`, and `Line`.
- PHP parity oracle (`conformance/`) pinning `sebastian/diff` 9.0.1 with 101 conformance fixtures covering all 28 abilities (26 covered, two with documented differences).
- Laravel for Rust 0.4 adapter crate (`laravel-rust-diff`) adding `DiffServiceProvider`, `DiffConfig` with `DIFF_*` environment variables, and container-managed `DiffService`.
- User documentation in `docs/`, `docs/home.toml`, cookbook recipes, migration guide, and compile-checked examples.
