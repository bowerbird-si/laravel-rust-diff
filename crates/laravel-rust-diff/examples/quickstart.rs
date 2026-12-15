//! Quick start: the README shows this program, and CI builds and runs it.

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
