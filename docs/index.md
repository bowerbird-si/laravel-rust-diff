# laravel-rust-diff

Rust port of `sebastian/diff` 9.0.1 for computing Myers line diffs, rendering unified and diff-only output, and parsing unified diffs on Laravel for Rust.

Community package, not affiliated with Laravel.

`laravel-rust-diff` splits its implementation into two crates:

- `laravel-rust-diff-core`: zero-dependency Myers linear-space diff engine, `Differ`, `StrictUnifiedDiffOutputBuilder`, `DiffOnlyOutputBuilder`, custom `DiffOutputBuilder` trait, and the unified diff `Parser` into `Diff`, `Chunk`, and `Line`.
- `laravel-rust-diff`: Laravel for Rust 0.4 adapter re-exporting all core types and adding `DiffServiceProvider`, `DiffConfig`, and a container-managed `DiffService`.

## Reading order

| If you want to... | Read |
| --- | --- |
| Install the crate and generate your first unified diff | [Getting started](getting-started.md) |
| Understand Myers diff, output builders, and the parser | [Builders and parser](builders-and-parser.md) |
| Copy complete diffing and patch-parsing recipes | [Cookbook](cookbook.md) |
| Look up options, environment variables, and errors | [Reference](reference.md) |
| Port PHP `sebastian/diff` code to Rust | [Migrating from PHP](migrating-from-php.md) |
| Diagnose configuration errors and formatting edge cases | [Troubleshooting](troubleshooting.md) |
