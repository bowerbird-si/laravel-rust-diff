// Ported from sebastian/diff 9.0.1 (a2df6626c1baf31d5a88674882a3072f151b5a26), BSD-3-Clause.

use crate::model::{Chunk, Diff, Line, LineType};

/// Unified diff parser producing [`Diff`], [`Chunk`], and [`Line`] structures.
///
/// Mirrors `SebastianBergmann\Diff\Parser` in PHP.
///
/// ```
/// use laravel_rust_diff_core::{LineType, Parser};
///
/// let patch = "--- a/demo.txt\n+++ b/demo.txt\n@@ -1,2 +1,2 @@\n keep\n-old\n+new\n";
/// let diffs = Parser::new().parse(patch);
/// assert_eq!(diffs.len(), 1);
/// assert_eq!(diffs[0].from(), "a/demo.txt");
/// assert_eq!(diffs[0].chunks()[0].lines()[1].line_type(), LineType::Removed);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct Parser;

impl Parser {
    /// Creates a new unified diff [`Parser`].
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Parses a unified diff string into a list of [`Diff`] entries.
    ///
    /// Mirrors `SebastianBergmann\Diff\Parser::parse()`.
    #[must_use]
    pub fn parse(&self, input: &str) -> Vec<Diff> {
        let mut lines = split_line_breaks(input);

        if matches!(lines.last(), Some(&"")) {
            lines.pop();
        }

        let line_count = lines.len();
        let mut diffs = Vec::new();
        let mut current_diff: Option<Diff> = None;
        let mut collected: Vec<&str> = Vec::new();
        let mut from_lines_left: usize = 0;
        let mut to_lines_left: usize = 0;

        let mut i = 0;
        while i < line_count {
            let line = lines[i];
            let next_line = lines.get(i + 1).copied();

            if from_lines_left > 0 || to_lines_left > 0 {
                let marker = line.as_bytes().first().copied().unwrap_or(b' ');

                if matches!(marker, b' ' | b'+' | b'-' | b'\\') {
                    collected.push(line);

                    if marker != b'+' && marker != b'\\' {
                        from_lines_left = from_lines_left.saturating_sub(1);
                    }

                    if marker != b'-' && marker != b'\\' {
                        to_lines_left = to_lines_left.saturating_sub(1);
                    }

                    i += 1;
                    continue;
                }

                from_lines_left = 0;
                to_lines_left = 0;
            }

            if let Some((_, start_range, _, end_range)) = parse_chunk_header(line) {
                from_lines_left = start_range;
                to_lines_left = end_range;
                collected.push(line);
                i += 1;
                continue;
            }

            if let Some(next) = next_line
                && let Some(from_file) = parse_file_header(line, "---")
                && let Some(to_file) = parse_file_header(next, "+++")
            {
                if let Some(mut diff) = current_diff.take() {
                    parse_file_diff(&mut diff, &collected);
                    diffs.push(diff);
                    collected.clear();
                }

                current_diff = Some(Diff::new(from_file, to_file, Vec::new()));
                i += 2;
                continue;
            }

            if is_metadata_header(line) {
                i += 1;
                continue;
            }

            collected.push(line);
            i += 1;
        }

        if let Some(mut diff) = current_diff
            && !collected.is_empty()
        {
            parse_file_diff(&mut diff, &collected);
            diffs.push(diff);
        }

        diffs
    }
}

fn parse_file_diff(diff: &mut Diff, lines: &[&str]) {
    let mut chunks: Vec<Chunk> = Vec::new();
    let mut diff_lines: Vec<Line> = Vec::new();

    for &line in lines {
        if let Some((start, start_range, end, end_range)) = parse_chunk_header(line) {
            chunks.push(Chunk::new(start, start_range, end, end_range, Vec::new()));
            diff_lines.clear();
            continue;
        }

        let (line_type, content) = parse_chunk_line(line);
        diff_lines.push(Line::new(line_type, content));

        if let Some(chunk) = chunks.last_mut() {
            chunk.set_lines(diff_lines.clone());
        }
    }

    diff.set_chunks(chunks);
}

/// Splits `input` on `\r\n`, `\r`, or `\n`, matching PHP's `preg_split('(\r\n|\r|\n)', $string)`.
fn split_line_breaks(input: &str) -> Vec<&str> {
    let bytes = input.as_bytes();
    let mut out = Vec::new();
    let mut start = 0;
    let mut i = 0;

    while i < bytes.len() {
        if bytes[i] == b'\r' {
            out.push(&input[start..i]);
            if i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                i += 2;
            } else {
                i += 1;
            }
            start = i;
        } else if bytes[i] == b'\n' {
            out.push(&input[start..i]);
            i += 1;
            start = i;
        } else {
            i += 1;
        }
    }

    out.push(&input[start..]);
    out
}

/// Matches `#^---\h+"?(?P<file>[^\v\t"]+)#` (or with `+++`).
fn parse_file_header<'a>(line: &'a str, prefix: &str) -> Option<&'a str> {
    let rest = line.strip_prefix(prefix)?;
    let bytes = rest.as_bytes();

    // Require at least one horizontal whitespace byte (`\h` in ASCII/UTF-8: space or tab).
    let mut pos = 0;
    while pos < bytes.len() && matches!(bytes[pos], b' ' | b'\t') {
        pos += 1;
    }
    if pos == 0 {
        return None;
    }

    if pos < bytes.len() && bytes[pos] == b'"' {
        pos += 1;
    }

    let file_start = pos;
    while pos < bytes.len() {
        let b = bytes[pos];
        if matches!(b, b'\t' | b'"' | b'\n' | 0x0b | 0x0c | b'\r') {
            break;
        }
        pos += 1;
    }

    if pos == file_start {
        return None;
    }

    Some(&rest[file_start..pos])
}

/// Matches `/^(?:diff --git |index [\da-f.]+|(?:---|\+\+\+) [ab]\/)/`.
fn is_metadata_header(line: &str) -> bool {
    if line.starts_with("diff --git ")
        || line.starts_with("--- a/")
        || line.starts_with("--- b/")
        || line.starts_with("+++ a/")
        || line.starts_with("+++ b/")
    {
        return true;
    }

    if let Some(rest) = line.strip_prefix("index ")
        && let Some(first) = rest.as_bytes().first().copied()
    {
        return first.is_ascii_digit() || matches!(first, b'a'..=b'f' | b'.');
    }

    false
}

/// Matches `/^@@\s+-(?P<start>\d+)(?:,\s*(?P<startrange>\d+))?\s+\+(?P<end>\d+)(?:,\s*(?P<endrange>\d+))?\s+@@/`.
fn parse_chunk_header(line: &str) -> Option<(usize, usize, usize, usize)> {
    let rest = line.strip_prefix("@@")?;
    let rest = skip_ascii_ws_one_or_more(rest)?;

    let rest = rest.strip_prefix('-')?;
    let (start, rest) = take_usize(rest)?;

    let (start_range, rest) = if let Some(after_comma) = rest.strip_prefix(',') {
        let after_ws = skip_ascii_ws(after_comma);
        let (range, after_range) = take_usize(after_ws)?;
        (range, after_range)
    } else {
        (1, rest)
    };

    let rest = skip_ascii_ws_one_or_more(rest)?;
    let rest = rest.strip_prefix('+')?;
    let (end, rest) = take_usize(rest)?;

    let (end_range, rest) = if let Some(after_comma) = rest.strip_prefix(',') {
        let after_ws = skip_ascii_ws(after_comma);
        let (range, after_range) = take_usize(after_ws)?;
        (range, after_range)
    } else {
        (1, rest)
    };

    let rest = skip_ascii_ws_one_or_more(rest)?;
    if !rest.starts_with("@@") {
        return None;
    }

    Some((start, start_range, end, end_range))
}

/// Matches `/^(?P<type>[+ -])?(?P<line>.*)/`.
fn parse_chunk_line(line: &str) -> (LineType, &str) {
    if let Some(rest) = line.strip_prefix('+') {
        (LineType::Added, rest)
    } else if let Some(rest) = line.strip_prefix('-') {
        (LineType::Removed, rest)
    } else if let Some(rest) = line.strip_prefix(' ') {
        (LineType::Unchanged, rest)
    } else {
        (LineType::Unchanged, line)
    }
}

fn is_pcre_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0c | b'\r')
}

fn skip_ascii_ws(s: &str) -> &str {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && is_pcre_ws(bytes[i]) {
        i += 1;
    }
    &s[i..]
}

fn skip_ascii_ws_one_or_more(s: &str) -> Option<&str> {
    let trimmed = skip_ascii_ws(s);
    if trimmed.len() == s.len() {
        None
    } else {
        Some(trimmed)
    }
}

fn take_usize(s: &str) -> Option<(usize, &str)> {
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 {
        return None;
    }
    let num = s[..i].parse::<usize>().unwrap_or(usize::MAX);
    Some((num, &s[i..]))
}
