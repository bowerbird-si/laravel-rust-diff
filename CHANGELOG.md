# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.1.0] - 2026-12-19

### Added

- Framework-free `laravel-rust-diff-core` crate porting `sebastian/diff` 9.0.1: `MyersDiff` linear-space algorithm, `Differ`, `StrictUnifiedDiffOutputBuilder`, `StrictUnifiedDiffOptions`, `DiffOnlyOutputBuilder`, custom `DiffOutputBuilder` trait, and the unified diff `Parser` into `Diff`, `Chunk`, and `Line`.
- PHP parity oracle (`conformance/`) pinning `sebastian/diff` 9.0.1 with 101 conformance fixtures covering all 28 abilities (26 covered, two with documented differences).
- Laravel for Rust 0.4 adapter crate (`laravel-rust-diff`) adding `DiffServiceProvider`, `DiffConfig` with `DIFF_*` environment variables, and container-managed `DiffService`.
- User documentation in `docs/`, `docs/home.toml`, cookbook recipes, migration guide, and compile-checked examples.
