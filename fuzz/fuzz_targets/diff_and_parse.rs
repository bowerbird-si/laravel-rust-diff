#![no_main]

use laravel_rust_diff_core::{Differ, Parser, StrictUnifiedDiffOutputBuilder};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if data.len() > 4096 {
        return;
    }
    let Ok(text) = std::str::from_utf8(data) else {
        return;
    };
    let split = text.floor_char_boundary(text.len() / 2);
    let (from, to) = text.split_at(split);
    let parser = Parser::new();

    for builder in [
        StrictUnifiedDiffOutputBuilder::for_files("Original", "New"),
        StrictUnifiedDiffOutputBuilder::unified(),
    ] {
        let patch = Differ::new(builder).diff(from, to);
        let parsed = parser.parse(&patch);
        if patch.is_empty() {
            assert!(parsed.is_empty());
        } else {
            assert!(!parsed.is_empty());
        }
    }
});
