//! Compile-checked tests backing every non-trivial snippet in `docs/` and `docs/home.toml`.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use laravel::{Application, config::Env};
use laravel_rust_diff::{
    DiffConfig, DiffEntry, DiffEntryKind, DiffError, DiffOutputBuilder, DiffService, DiffServiceProvider,
    Differ, LineType, MyersDiff, Parser, StrictUnifiedDiffOptions, StrictUnifiedDiffOutputBuilder,
};

#[test]
fn home_toml_examples() {
    // Example 1: Generate a strict unified diff
    let builder = StrictUnifiedDiffOutputBuilder::for_files("a/app.toml", "b/app.toml");
    let differ = Differ::new(builder);
    let patch = differ.diff("port = 8080\n", "port = 9090\n");
    assert_eq!(
        patch,
        "--- a/app.toml\n+++ b/app.toml\n@@ -1 +1 @@\n-port = 8080\n+port = 9090\n"
    );

    // Example 2: Parse a unified diff into hunks
    let sample = "--- a/demo.txt\n+++ b/demo.txt\n@@ -1,2 +1,2 @@\n keep\n-old\n+new\n";
    let diffs = Parser::new().parse(sample);
    assert_eq!(diffs[0].from(), "a/demo.txt");
    assert_eq!(diffs[0].chunks()[0].lines()[1].line_type(), LineType::Removed);
    assert_eq!(diffs[0].chunks()[0].lines()[2].line_type(), LineType::Added);

    // Example 3: Register DiffServiceProvider in Laravel
    let _app = Application::configure()
        .with_providers(|providers| {
            providers.add(DiffServiceProvider);
        })
        .with_config(|config, _| {
            config.set(DiffConfig::default().with_context_lines(2));
        });
}

#[tokio::test]
async fn getting_started_laravel_setup() {
    let app = Application::configure()
        .replace_env(Env::from_iter([("APP_ENV", "testing".to_owned())]))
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
    let out = service.diff("line 1\nline 2\n", "line 1\nline 3\n");
    assert_eq!(
        out,
        "--- before.txt\n+++ after.txt\n@@ -1,2 +1,2 @@\n line 1\n-line 2\n+line 3\n"
    );
}

#[test]
fn builders_and_parser_myers_snippet() {
    let script = MyersDiff::new().calculate(&["alpha", "beta", "gamma"], &["alpha", "delta", "gamma"]);
    assert_eq!(script.len(), 4);
    assert_eq!(script[1].kind(), DiffEntryKind::Removed);
    assert_eq!(script[2].kind(), DiffEntryKind::Added);
}

#[test]
fn cookbook_timestamped_patch() -> Result<(), DiffError> {
    let options = StrictUnifiedDiffOptions::for_files("a/settings.ini", "b/settings.ini")
        .with_from_file_date("2026-01-15 10:00:00 +0000")
        .with_to_file_date("2026-01-16 12:30:00 +0000")
        .with_collapse_ranges(false)
        .with_context_lines(3);

    let builder = StrictUnifiedDiffOutputBuilder::new(options)?;
    let patch = Differ::new(builder).diff("mode=dev\n", "mode=prod\n");
    assert_eq!(
        patch,
        "--- a/settings.ini\t2026-01-15 10:00:00 +0000\n+++ b/settings.ini\t2026-01-16 12:30:00 +0000\n@@ -1,1 +1,1 @@\n-mode=dev\n+mode=prod\n"
    );
    Ok(())
}

#[test]
fn cookbook_assertion_diff() -> Result<(), DiffError> {
    let options = StrictUnifiedDiffOptions::with_custom_header("--- Expected\n+++ Actual\n")
        .with_add_line_numbers(false)
        .with_emit_diff_line_end_warning(true)
        .with_emit_no_line_end_eof_warning(false);

    let builder = StrictUnifiedDiffOutputBuilder::new(options)?;
    let diff = Differ::new(builder).diff("alpha", "beta");
    assert_eq!(diff, "--- Expected\n+++ Actual\n@@ @@\n-alpha\n+beta\n");
    Ok(())
}

#[test]
fn cookbook_custom_output_builder() {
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

    let summary = Differ::new(SummaryBuilder).diff("a\nb\nc\n", "a\nx\ny\nc\n");
    assert_eq!(summary, "added=2 removed=1 unchanged=2");
}

#[tokio::test]
async fn cookbook_parse_multifile_patch_in_laravel_service() {
    let app = Application::configure()
        .replace_env(Env::from_iter([("APP_ENV", "testing".to_owned())]))
        .with_providers(|providers| {
            providers.add(DiffServiceProvider);
        })
        .try_create()
        .expect("application configuration is valid");
    app.boot().await.expect("application boots cleanly");

    let patch = concat!(
        "--- a/one.txt\n+++ b/one.txt\n@@ -1,2 +1,2 @@\n keep\n-old\n+new\n",
        "--- a/two.txt\n+++ b/two.txt\n@@ -1 +1,2 @@\n same\n+extra\n",
    );

    let service = app.resolve::<DiffService>().await;
    let stats: Vec<(String, usize, usize)> = service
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
        .collect();

    assert_eq!(
        stats,
        vec![("b/one.txt".to_owned(), 1, 1), ("b/two.txt".to_owned(), 1, 0)]
    );
}

#[test]
fn migrating_from_php_example() -> Result<(), DiffError> {
    let options = StrictUnifiedDiffOptions::for_files("old.txt", "new.txt").with_context_lines(2);
    let builder = StrictUnifiedDiffOutputBuilder::new(options)?;
    let differ = Differ::new(builder);
    let patch = differ.diff("a\nb\nc\n", "a\nx\nc\n");

    let diffs = Parser::new().parse(&patch);
    assert_eq!(diffs.len(), 1);
    Ok(())
}
