//! Additional unit and property tests covering custom output builders,
//! model types, iteration, round-tripping, and edge cases.

#![allow(clippy::expect_used, clippy::unwrap_used)]

use laravel_rust_diff_core::{
    Chunk, Diff, DiffEntry, DiffEntryKind, DiffOutputBuilder, Differ, Line, LineType, MyersDiff, Parser,
    StrictUnifiedDiffOptions, StrictUnifiedDiffOutputBuilder,
};

struct CountChangesBuilder;

impl DiffOutputBuilder for CountChangesBuilder {
    fn get_diff(&self, diff: &[DiffEntry<String>]) -> String {
        let added = diff.iter().filter(|e| e.kind().is_added()).count();
        let removed = diff.iter().filter(|e| e.kind().is_removed()).count();
        format!("+{added} -{removed}")
    }
}

#[test]
fn custom_output_builder_works_with_differ() {
    let differ = Differ::new(CountChangesBuilder);
    assert_eq!(differ.diff("a\nb\nc\n", "a\nx\ny\nc\n"), "+2 -1");

    let boxed: Box<dyn DiffOutputBuilder> = Box::new(CountChangesBuilder);
    let dyn_differ = Differ::new(boxed);
    assert_eq!(dyn_differ.diff("a\n", "b\n"), "+1 -1");
}

#[test]
fn model_diff_chunk_line_accessors_and_iteration() {
    let default_line = Line::default();
    assert_eq!(default_line.content(), "");
    assert_eq!(default_line.line_type(), LineType::Unchanged);
    assert!(default_line.is_unchanged());
    assert!(!default_line.is_added());
    assert!(!default_line.is_removed());

    let added = Line::new(LineType::Added, "new line");
    assert!(added.is_added());
    assert_eq!(added.content(), "new line");

    let removed = Line::new(LineType::Removed, "old line");
    assert!(removed.is_removed());
    assert_eq!(removed.content(), "old line");

    let mut chunk = Chunk::default();
    assert_eq!(chunk.start(), 0);
    assert_eq!(chunk.start_range(), 1);
    assert_eq!(chunk.end(), 0);
    assert_eq!(chunk.end_range(), 1);
    assert!(chunk.lines().is_empty());

    chunk.set_lines(vec![default_line.clone(), removed.clone(), added.clone()]);
    assert_eq!((&chunk).into_iter().count(), 3);
    let owned_lines: Vec<Line> = chunk.clone().into_iter().collect();
    assert_eq!(owned_lines, vec![default_line, removed, added]);

    let mut diff = Diff::new("a.txt", "b.txt", Vec::new());
    assert_eq!(diff.from(), "a.txt");
    assert_eq!(diff.to(), "b.txt");
    assert!(diff.chunks().is_empty());

    diff.set_chunks(vec![chunk.clone()]);
    assert_eq!((&diff).into_iter().count(), 1);
    let owned_chunks: Vec<Chunk> = diff.into_iter().collect();
    assert_eq!(owned_chunks, vec![chunk]);
}

#[test]
fn myers_round_trip_property_across_deterministic_inputs() {
    let myers = MyersDiff::new();
    let alphabet = ["a", "b", "c", "d", "e"];
    let mut seed: u64 = 0x5EED_CAFE_1234_5678;

    let mut next_u64 = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        seed
    };

    for trial in 0..250 {
        let n = (next_u64() % 45) as usize;
        let m = (next_u64() % 45) as usize;
        let from: Vec<&str> = (0..n).map(|_| alphabet[(next_u64() % 5) as usize]).collect();
        let to: Vec<&str> = (0..m).map(|_| alphabet[(next_u64() % 5) as usize]).collect();

        let script = myers.calculate(&from, &to);
        let mut rebuilt_from = Vec::new();
        let mut rebuilt_to = Vec::new();

        for entry in &script {
            match entry.kind() {
                DiffEntryKind::Old => {
                    rebuilt_from.push(*entry.value());
                    rebuilt_to.push(*entry.value());
                }
                DiffEntryKind::Removed => rebuilt_from.push(*entry.value()),
                DiffEntryKind::Added => rebuilt_to.push(*entry.value()),
                _ => panic!("unexpected kind from MyersDiff"),
            }
        }

        assert_eq!(rebuilt_from, from, "from mismatch on trial {trial}");
        assert_eq!(rebuilt_to, to, "to mismatch on trial {trial}");
    }
}

#[test]
fn strict_unified_round_trips_through_parser() {
    let builder = StrictUnifiedDiffOutputBuilder::new(
        StrictUnifiedDiffOptions::for_files("a/notes.txt", "b/notes.txt")
            .with_context_lines(2)
            .with_common_line_threshold(4),
    )
    .expect("valid options");
    let differ = Differ::new(builder);

    let from = "1\n2\n3\nold\n5\n6\n7\n8\n9\n10\nold2\n12\n";
    let to = "1\n2\n3\nnew\n5\n6\n7\n8\n9\n10\nnew2\n12\n";
    let patch = differ.diff(from, to);

    let diffs = Parser::new().parse(&patch);
    assert_eq!(diffs.len(), 1);
    assert_eq!(diffs[0].from(), "a/notes.txt");
    assert_eq!(diffs[0].to(), "b/notes.txt");
    assert_eq!(diffs[0].chunks().len(), 2);
}

#[test]
fn split_string_by_lines_matches_php_cases() {
    assert!(Differ::<StrictUnifiedDiffOutputBuilder>::split_string_by_lines("").is_empty());
    assert_eq!(
        Differ::<StrictUnifiedDiffOutputBuilder>::split_string_by_lines("a"),
        vec!["a"]
    );
    assert_eq!(
        Differ::<StrictUnifiedDiffOutputBuilder>::split_string_by_lines("a\n"),
        vec!["a\n"]
    );
    assert_eq!(
        Differ::<StrictUnifiedDiffOutputBuilder>::split_string_by_lines("a\r"),
        vec!["a\r"]
    );
    assert_eq!(
        Differ::<StrictUnifiedDiffOutputBuilder>::split_string_by_lines("a\r\n"),
        vec!["a\r\n"]
    );
    assert_eq!(
        Differ::<StrictUnifiedDiffOutputBuilder>::split_string_by_lines("A\r\nB\n\nC\r"),
        vec!["A\r\n", "B\n", "\n", "C\r"]
    );
    assert_eq!(
        Differ::<StrictUnifiedDiffOutputBuilder>::split_string_by_lines("A\rB\n"),
        vec!["A\rB\n"]
    );
}

#[test]
fn parser_file_names_are_text() {
    let parser = Parser::new();

    // The NEL character ends a file name, as it does in PHP.
    let diffs = parser.parse("--- a\u{85}b\t2026-01-01\n+++ b\n@@ -1 +1 @@\n");
    assert_eq!(diffs[0].from(), "a");
    assert_eq!(diffs[0].to(), "b");

    // PHP matches this header too, with the one-byte name `0xc2`; here the name is empty.
    let diffs = parser.parse("--- \u{85}b\n+++ b\n@@ -1 +1 @@\n");
    assert_eq!(diffs.len(), 1);
    assert_eq!((diffs[0].from(), diffs[0].to()), ("", "b"));

    // PHP matches bytes and cuts these names inside the character (its `from()` holds `a/`
    // and the first byte of `內`, which is invalid UTF-8). The port reads text and keeps them.
    let diffs = parser.parse("--- a/內容.txt\n+++ b/內容.txt\n@@ -1 +1 @@\n");
    assert_eq!(diffs[0].from(), "a/內容.txt");
    assert_eq!(diffs[0].to(), "b/內容.txt");
}

#[test]
fn unified_preset_matches_phpunit_style() {
    let differ = Differ::new(StrictUnifiedDiffOutputBuilder::unified());
    assert_eq!(
        differ.diff("foo\r\n", "foo\n"),
        "--- Original\n+++ New\n@@ @@\n #Warning: Strings contain different line endings!\n-foo\r\n+foo\n"
    );
}
