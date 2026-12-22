#![no_main]

use laravel_rust_diff_core::Parser;
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(input) = std::str::from_utf8(data) {
        let diffs = Parser::new().parse(input);
        for diff in &diffs {
            let _ = (diff.from(), diff.to(), diff.chunks().len());
        }
    }
});
