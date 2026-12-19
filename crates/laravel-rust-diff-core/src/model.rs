// Ported from sebastian/diff 9.0.1 (a2df6626c1baf31d5a88674882a3072f151b5a26), BSD-3-Clause.

/// Classification of a line inside a parsed unified diff [`Chunk`].
///
/// Mirrors `Line::ADDED`, `Line::REMOVED`, and `Line::UNCHANGED` in `sebastian/diff`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum LineType {
    /// Line added in the target file (`Line::ADDED = 1`).
    Added,
    /// Line removed from the original file (`Line::REMOVED = 2`).
    Removed,
    /// Unchanged context line (`Line::UNCHANGED = 3`).
    #[default]
    Unchanged,
}

impl LineType {
    /// Returns the numeric code used by `SebastianBergmann\Diff\Line` in PHP.
    #[must_use]
    pub const fn as_php_code(self) -> u8 {
        match self {
            Self::Added => 1,
            Self::Removed => 2,
            Self::Unchanged => 3,
        }
    }
}

/// A single line inside a parsed unified diff [`Chunk`].
///
/// Mirrors `SebastianBergmann\Diff\Line` in PHP.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    line_type: LineType,
    content: String,
}

impl Line {
    /// Creates a new [`Line`] with `line_type` and `content`.
    ///
    /// Mirrors `SebastianBergmann\Diff\Line::__construct()`.
    #[must_use]
    pub fn new(line_type: LineType, content: impl Into<String>) -> Self {
        Self {
            line_type,
            content: content.into(),
        }
    }

    /// Returns the line text without its leading `+`, `-`, or space marker.
    ///
    /// Mirrors `SebastianBergmann\Diff\Line::content()`.
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }

    /// Returns the [`LineType`] of this line.
    ///
    /// Mirrors `SebastianBergmann\Diff\Line::type()`.
    #[must_use]
    pub const fn line_type(&self) -> LineType {
        self.line_type
    }

    /// Returns `true` if this line was added (`Line::isAdded()`).
    #[must_use]
    pub const fn is_added(&self) -> bool {
        matches!(self.line_type, LineType::Added)
    }

    /// Returns `true` if this line was removed (`Line::isRemoved()`).
    #[must_use]
    pub const fn is_removed(&self) -> bool {
        matches!(self.line_type, LineType::Removed)
    }

    /// Returns `true` if this line is unchanged context (`Line::isUnchanged()`).
    #[must_use]
    pub const fn is_unchanged(&self) -> bool {
        matches!(self.line_type, LineType::Unchanged)
    }
}

/// A unified diff hunk (`@@ -start,start_range +end,end_range @@`) and its [`Line`]s.
///
/// Mirrors `SebastianBergmann\Diff\Chunk` in PHP.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    start: usize,
    start_range: usize,
    end: usize,
    end_range: usize,
    lines: Vec<Line>,
}

impl Default for Chunk {
    fn default() -> Self {
        Self {
            start: 0,
            start_range: 1,
            end: 0,
            end_range: 1,
            lines: Vec::new(),
        }
    }
}

impl Chunk {
    /// Creates a new [`Chunk`] with explicit range coordinates and lines.
    ///
    /// Mirrors `SebastianBergmann\Diff\Chunk::__construct()`.
    #[must_use]
    pub const fn new(
        start: usize,
        start_range: usize,
        end: usize,
        end_range: usize,
        lines: Vec<Line>,
    ) -> Self {
        Self {
            start,
            start_range,
            end,
            end_range,
            lines,
        }
    }

    /// Returns the starting line number in the original file (`Chunk::start()`).
    #[must_use]
    pub const fn start(&self) -> usize {
        self.start
    }

    /// Returns the line count in the original file (`Chunk::startRange()`).
    #[must_use]
    pub const fn start_range(&self) -> usize {
        self.start_range
    }

    /// Returns the starting line number in the target file (`Chunk::end()`).
    #[must_use]
    pub const fn end(&self) -> usize {
        self.end
    }

    /// Returns the line count in the target file (`Chunk::endRange()`).
    #[must_use]
    pub const fn end_range(&self) -> usize {
        self.end_range
    }

    /// Returns the lines belonging to this hunk (`Chunk::lines()`).
    #[must_use]
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    /// Replaces the lines belonging to this hunk (`Chunk::setLines()`).
    pub fn set_lines(&mut self, lines: Vec<Line>) {
        self.lines = lines;
    }

    /// Appends a line to this hunk.
    pub(crate) fn push_line(&mut self, line: Line) {
        self.lines.push(line);
    }
}

impl IntoIterator for Chunk {
    type Item = Line;
    type IntoIter = std::vec::IntoIter<Line>;

    fn into_iter(self) -> Self::IntoIter {
        self.lines.into_iter()
    }
}

impl<'a> IntoIterator for &'a Chunk {
    type Item = &'a Line;
    type IntoIter = std::slice::Iter<'a, Line>;

    fn into_iter(self) -> Self::IntoIter {
        self.lines.iter()
    }
}

/// A parsed file-level unified diff containing file paths and [`Chunk`] hunks.
///
/// Mirrors `SebastianBergmann\Diff\Diff` in PHP.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diff {
    from: String,
    to: String,
    chunks: Vec<Chunk>,
}

impl Diff {
    /// Creates a new [`Diff`] for `from` and `to` with the given `chunks`.
    ///
    /// Mirrors `SebastianBergmann\Diff\Diff::__construct()`.
    #[must_use]
    pub fn new(from: impl Into<String>, to: impl Into<String>, chunks: Vec<Chunk>) -> Self {
        Self {
            from: from.into(),
            to: to.into(),
            chunks,
        }
    }

    /// Returns the original file header name (`Diff::from()`).
    #[must_use]
    pub fn from(&self) -> &str {
        &self.from
    }

    /// Returns the target file header name (`Diff::to()`).
    #[must_use]
    pub fn to(&self) -> &str {
        &self.to
    }

    /// Returns the parsed hunks for this file diff (`Diff::chunks()`).
    #[must_use]
    pub fn chunks(&self) -> &[Chunk] {
        &self.chunks
    }

    /// Replaces the hunks for this file diff (`Diff::setChunks()`).
    pub fn set_chunks(&mut self, chunks: Vec<Chunk>) {
        self.chunks = chunks;
    }
}

impl IntoIterator for Diff {
    type Item = Chunk;
    type IntoIter = std::vec::IntoIter<Chunk>;

    fn into_iter(self) -> Self::IntoIter {
        self.chunks.into_iter()
    }
}

impl<'a> IntoIterator for &'a Diff {
    type Item = &'a Chunk;
    type IntoIter = std::slice::Iter<'a, Chunk>;

    fn into_iter(self) -> Self::IntoIter {
        self.chunks.iter()
    }
}
