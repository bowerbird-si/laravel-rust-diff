//! Integration tests for the Laravel adapter crate (`DiffConfig`, `DiffService`,
//! and `DiffServiceProvider`).

#![allow(clippy::expect_used, clippy::unwrap_used)]

use laravel::{Application, config::Env};
use laravel_rust_diff::{
    DiffConfig, DiffError, DiffOnlyOutputBuilder, DiffService, DiffServiceProvider, LineType, MyersDiff,
    Parser, StrictUnifiedDiffOutputBuilder,
};

#[test]
fn types_are_send_and_sync() {
    fn assert_send_sync<T: Send + Sync>() {}
    assert_send_sync::<DiffConfig>();
    assert_send_sync::<DiffService>();
    assert_send_sync::<DiffServiceProvider>();
    assert_send_sync::<StrictUnifiedDiffOutputBuilder>();
    assert_send_sync::<DiffOnlyOutputBuilder>();
    assert_send_sync::<MyersDiff>();
    assert_send_sync::<Parser>();
}

#[test]
fn config_from_env_parses_overrides() {
    let env = Env::from_iter([
        ("DIFF_FROM_FILE", "before.txt".to_owned()),
        ("DIFF_TO_FILE", "after.txt".to_owned()),
        ("DIFF_CONTEXT_LINES", "1".to_owned()),
        ("DIFF_COMMON_LINE_THRESHOLD", "4".to_owned()),
        ("DIFF_ADD_LINE_NUMBERS", "false".to_owned()),
        ("DIFF_COLLAPSE_RANGES", "false".to_owned()),
        ("DIFF_EMIT_LINE_END_WARNING", "true".to_owned()),
        ("DIFF_EMIT_EOF_WARNING", "false".to_owned()),
    ]);

    let cfg = DiffConfig::from_env(&env);

    assert_eq!(cfg.from_file, "before.txt");
    assert_eq!(cfg.to_file, "after.txt");
    assert_eq!(cfg.context_lines, 1);
    assert_eq!(cfg.common_line_threshold, 4);
    assert!(!cfg.add_line_numbers);
    assert!(!cfg.collapse_ranges);
    assert!(cfg.emit_diff_line_end_warning);
    assert!(!cfg.emit_no_line_end_eof_warning);

    let service = DiffService::new(cfg).expect("valid env config");
    assert_eq!(
        service.diff("a", "b"),
        "--- before.txt\n+++ after.txt\n@@ @@\n-a\n+b\n"
    );
}

#[test]
fn config_validation_rejects_zero_threshold() {
    let cfg = DiffConfig::default().with_common_line_threshold(0);
    let err = DiffService::new(cfg).expect_err("zero threshold must fail");
    assert!(matches!(
        err,
        DiffError::InvalidConfiguration {
            option: "commonLineThreshold",
            ..
        }
    ));
}

#[tokio::test]
async fn service_provider_binds_diff_service_in_container() {
    let app = Application::configure()
        .replace_env(Env::from_iter([("APP_ENV", "testing".to_owned())]))
        .with_providers(|providers| {
            providers.add(DiffServiceProvider);
        })
        .with_config(|config, _| {
            config.set(
                DiffConfig::default()
                    .with_from_file("old.txt")
                    .with_to_file("new.txt")
                    .with_context_lines(1),
            );
        })
        .try_create()
        .expect("create laravel application");
    app.boot().await.expect("boot laravel application");

    let service = app.resolve::<DiffService>().await;

    let patch = service.diff("1\n2\n3\n4\n5\n", "1\n2\nX\n4\n5\n");
    assert_eq!(
        patch,
        "--- old.txt\n+++ new.txt\n@@ -2,3 +2,3 @@\n 2\n-3\n+X\n 4\n"
    );

    let custom_files = service.diff_files("a/item.txt", "x\n", "b/item.txt", "y\n");
    assert_eq!(
        custom_files,
        "--- a/item.txt\n+++ b/item.txt\n@@ -1 +1 @@\n-x\n+y\n"
    );

    assert_eq!(service.diff_only("keep\nold\n", "keep\nnew\n"), "-old\n+new\n");

    let parsed = service.parse(&patch);
    assert_eq!(parsed.len(), 1);
    assert_eq!(parsed[0].chunks()[0].lines()[1].line_type(), LineType::Removed);
    assert_eq!(parsed[0].chunks()[0].lines()[2].line_type(), LineType::Added);
}

#[tokio::test]
async fn service_provider_does_not_boot_with_an_invalid_config() {
    let app = Application::configure()
        .replace_env(Env::from_iter([("APP_ENV", "testing".to_owned())]))
        .with_providers(|providers| {
            providers.add(DiffServiceProvider);
        })
        .with_config(|config, _| {
            config.set(DiffConfig::default().with_common_line_threshold(0));
        })
        .try_create()
        .expect("create laravel application");

    let Err(error) = app.boot().await else {
        panic!("boot accepted a zero common_line_threshold");
    };
    assert!(format!("{error:#}").contains("commonLineThreshold"), "{error:#}");
}
