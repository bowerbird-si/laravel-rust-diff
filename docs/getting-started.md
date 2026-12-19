# Getting started

Install `laravel-rust-diff` or its framework-free core crate, generate a unified diff, parse it into hunks, and register the Laravel service provider.

## Prerequisites

- Rust 1.99 or newer (edition 2024).
- For the Laravel adapter: `laravel-rust` 0.4.

## Install

Add the Laravel adapter crate to your project:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-diff laravel-rust-diff
```

If you do not need Laravel integration, depend on the zero-dependency core crate directly:

```shellscript
cargo add --git https://github.com/bowerbird-si/laravel-rust-diff laravel-rust-diff-core
```

## Minimal example

Generate a strict unified diff between two strings and parse the patch back into structured hunks:

```rust
use laravel_rust_diff::{Differ, LineType, Parser, StrictUnifiedDiffOutputBuilder};

fn main() {
    let builder = StrictUnifiedDiffOutputBuilder::for_files("a/config.toml", "b/config.toml");
    let differ = Differ::new(builder);

    let before = "host = \"localhost\"\nport = 8080\ndebug = false\n";
    let after = "host = \"localhost\"\nport = 9090\ndebug = true\n";

    let patch = differ.diff(before, after);
    print!("{patch}");

    let diffs = Parser::new().parse(&patch);
    let diff = &diffs[0];
    let added = diff
        .chunks()
        .iter()
        .flat_map(|chunk| chunk.lines())
        .filter(|line| line.line_type() == LineType::Added)
        .count();

    assert_eq!(diff.from(), "a/config.toml");
    assert_eq!(diff.to(), "b/config.toml");
    assert_eq!(added, 2);
}
```

Output:

```diff
--- a/config.toml
+++ b/config.toml
@@ -1,3 +1,3 @@
 host = "localhost"
-port = 8080
-debug = false
+port = 9090
+debug = true
```

## Laravel setup

Register `DiffServiceProvider` when configuring your `laravel::Application`. It loads `DiffConfig` from `DIFF_*` environment variables and binds a shared `DiffService` in the service container:

```rust
use laravel::Application;
use laravel_rust_diff::{DiffConfig, DiffService, DiffServiceProvider};

async fn boot_example() -> String {
    let app = Application::configure()
        .with_providers(|providers| {
            providers.add(DiffServiceProvider);
        })
        .with_config(|config, _| {
            config.set(
                DiffConfig::default()
                    .with_from_file("before.txt")
                    .with_to_file("after.txt")
                    .with_context_lines(2),
            );
        })
        .try_create()
        .expect("application configuration is valid");
    app.boot().await.expect("application boots cleanly");

    let service = app.resolve::<DiffService>().await;
    service.diff("line 1\nline 2\n", "line 1\nline 3\n")
}
```

## Next

- Read [Builders and parser](builders-and-parser.md) for all output formats and parser rules.
- Copy end-to-end patterns from the [Cookbook](cookbook.md).
- Check [Reference](reference.md) for every option, environment variable, and error variant.
