// Ported from sebastian/diff 9.0.1 (a2df6626c1baf31d5a88674882a3072f151b5a26), BSD-3-Clause.

use crate::differ::{DiffEntry, DiffEntryKind};

/// Linear-space variant of Eugene W. Myers' O((N + M) * D) diff algorithm
/// ("An O(ND) Difference Algorithm and Its Variations", 1986, section 4b).
///
/// Mirrors `SebastianBergmann\Diff\MyersDiff` in PHP.
///
/// Time complexity is O((N + M) * D) and space complexity is O(N + M), where N and M
/// are the input lengths and D is the minimum edit distance. Within every contiguous
/// run of non-matching entries, all [`DiffEntryKind::Removed`] entries are emitted
/// before any [`DiffEntryKind::Added`] entries, matching conventional `diff(1)` output.
///
/// ```
/// use laravel_rust_diff_core::{DiffEntryKind, MyersDiff};
///
/// let entries = MyersDiff::new().calculate(&["a", "b", "c"], &["a", "d", "c"]);
/// assert_eq!(entries.len(), 4);
/// assert_eq!(entries[0].kind(), DiffEntryKind::Old);
/// assert_eq!(entries[1].kind(), DiffEntryKind::Removed);
/// assert_eq!(entries[2].kind(), DiffEntryKind::Added);
/// assert_eq!(entries[3].kind(), DiffEntryKind::Old);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct MyersDiff;

enum WorkItem {
    Range {
        a_lo: usize,
        a_hi: usize,
        b_lo: usize,
        b_hi: usize,
    },
    EmitOld {
        a_lo: usize,
        a_hi: usize,
    },
}

impl MyersDiff {
    /// Creates a new [`MyersDiff`] calculator.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Computes a normalized minimal edit script transforming `from` into `to`.
    ///
    /// Mirrors `SebastianBergmann\Diff\MyersDiff::calculate()`.
    #[must_use]
    pub fn calculate<T: PartialEq + Clone>(&self, from: &[T], to: &[T]) -> Vec<DiffEntry<T>> {
        let mut raw = Vec::with_capacity(from.len().max(to.len()));
        let mut vf = Vec::new();
        let mut vb = Vec::new();
        let mut stack = vec![WorkItem::Range {
            a_lo: 0,
            a_hi: from.len(),
            b_lo: 0,
            b_hi: to.len(),
        }];

        while let Some(item) = stack.pop() {
            match item {
                WorkItem::EmitOld { a_lo, a_hi } => {
                    for token in &from[a_lo..a_hi] {
                        raw.push(DiffEntry::new(token.clone(), DiffEntryKind::Old));
                    }
                }
                WorkItem::Range {
                    mut a_lo,
                    mut a_hi,
                    mut b_lo,
                    mut b_hi,
                } => {
                    // Trim common prefix.
                    while a_lo < a_hi && b_lo < b_hi && from[a_lo] == to[b_lo] {
                        raw.push(DiffEntry::new(from[a_lo].clone(), DiffEntryKind::Old));
                        a_lo += 1;
                        b_lo += 1;
                    }

                    // Trim common suffix; defer emission until after the middle is processed.
                    let orig_a_hi = a_hi;
                    while a_lo < a_hi && b_lo < b_hi && from[a_hi - 1] == to[b_hi - 1] {
                        a_hi -= 1;
                        b_hi -= 1;
                    }

                    if a_hi < orig_a_hi {
                        stack.push(WorkItem::EmitOld {
                            a_lo: a_hi,
                            a_hi: orig_a_hi,
                        });
                    }

                    let n = a_hi - a_lo;
                    let m = b_hi - b_lo;

                    if n == 0 {
                        for token in &to[b_lo..b_hi] {
                            raw.push(DiffEntry::new(token.clone(), DiffEntryKind::Added));
                        }
                    } else if m == 0 {
                        for token in &from[a_lo..a_hi] {
                            raw.push(DiffEntry::new(token.clone(), DiffEntryKind::Removed));
                        }
                    } else {
                        // Push in reverse execution order: left range, middle snake, right range.
                        match Self::find_middle_snake(from, a_lo, a_hi, to, b_lo, b_hi, &mut vf, &mut vb) {
                            // Both smaller ranges must be smaller than this one for the loop to end.
                            Some((xs, ys, xe, ye)) if (xs > 0 || ys > 0) && (xs < n || ys < m) => {
                                stack.push(WorkItem::Range {
                                    a_lo: a_lo + xe,
                                    a_hi,
                                    b_lo: b_lo + ye,
                                    b_hi,
                                });
                                if xs < xe {
                                    stack.push(WorkItem::EmitOld {
                                        a_lo: a_lo + xs,
                                        a_hi: a_lo + xe,
                                    });
                                }
                                stack.push(WorkItem::Range {
                                    a_lo,
                                    a_hi: a_lo + xs,
                                    b_lo,
                                    b_hi: b_lo + ys,
                                });
                            }
                            // PHP throws `NoMiddleSnakeFoundException` when the search finds
                            // nothing. Then, or with a snake that leaves a range unchanged, the
                            // range is emitted as removed then added.
                            _ => {
                                for token in &from[a_lo..a_hi] {
                                    raw.push(DiffEntry::new(token.clone(), DiffEntryKind::Removed));
                                }
                                for token in &to[b_lo..b_hi] {
                                    raw.push(DiffEntry::new(token.clone(), DiffEntryKind::Added));
                                }
                            }
                        }
                    }
                }
            }
        }

        Self::normalize(raw)
    }

    /// Within each contiguous run of non-matching entries, emits all `Removed`
    /// tokens before any `Added` tokens.
    fn normalize<T>(diff: Vec<DiffEntry<T>>) -> Vec<DiffEntry<T>> {
        let mut result = Vec::with_capacity(diff.len());
        let mut adds = Vec::new();

        for entry in diff {
            if entry.kind() == DiffEntryKind::Old {
                result.append(&mut adds);
                result.push(entry);
            } else if entry.kind() == DiffEntryKind::Removed {
                result.push(entry);
            } else {
                adds.push(entry);
            }
        }

        result.append(&mut adds);
        result
    }

    /// Finds the middle snake of an optimal D-path through the edit graph using
    /// bidirectional search. Returns `(x_start, y_start, x_end, y_end)` relative to `(a_lo, b_lo)`.
    #[allow(clippy::too_many_arguments)]
    fn find_middle_snake<T: PartialEq>(
        a: &[T],
        a_lo: usize,
        a_hi: usize,
        b: &[T],
        b_lo: usize,
        b_hi: usize,
        vf: &mut Vec<isize>,
        vb: &mut Vec<isize>,
    ) -> Option<(usize, usize, usize, usize)> {
        let n = (a_hi - a_lo) as isize;
        let m = (b_hi - b_lo) as isize;
        let delta = n - m;
        let delta_is_odd = (delta & 1) != 0;
        let max_d = (n + m + 1) / 2;
        let offset = max_d + 1;
        let size = (2 * max_d + 2) as usize;
        vf.clear();
        vf.resize(size, 0);
        vb.clear();
        vb.resize(size, 0);

        for d in 0..=max_d {
            // Forward pass.
            let mut k = -d;
            while k <= d {
                let idx = (offset + k) as usize;
                let mut x = if k == -d || (k != d && vf[idx - 1] < vf[idx + 1]) {
                    vf[idx + 1]
                } else {
                    vf[idx - 1] + 1
                };
                let mut y = x - k;
                let xs = x;
                let ys = y;

                while x < n && y < m && a[a_lo + x as usize] == b[b_lo + y as usize] {
                    x += 1;
                    y += 1;
                }

                vf[idx] = x;

                if delta_is_odd {
                    let kb = delta - k;
                    if kb > -d && kb < d && vf[idx] + vb[(offset + kb) as usize] >= n {
                        return Some((xs as usize, ys as usize, x as usize, y as usize));
                    }
                }

                k += 2;
            }

            // Backward pass.
            let mut k = -d;
            while k <= d {
                let idx = (offset + k) as usize;
                let mut x = if k == -d || (k != d && vb[idx - 1] < vb[idx + 1]) {
                    vb[idx + 1]
                } else {
                    vb[idx - 1] + 1
                };
                let mut y = x - k;
                let xs = x;
                let ys = y;

                while x < n && y < m && a[a_lo + (n - 1 - x) as usize] == b[b_lo + (m - 1 - y) as usize] {
                    x += 1;
                    y += 1;
                }

                vb[idx] = x;

                if !delta_is_odd {
                    let kf = delta - k;
                    if kf >= -d && kf <= d && vf[(offset + kf) as usize] + vb[idx] >= n {
                        return Some((
                            (n - x) as usize,
                            (m - y) as usize,
                            (n - xs) as usize,
                            (m - ys) as usize,
                        ));
                    }
                }
                k += 2;
            }
        }

        // Unreachable when n > 0 and m > 0: Myers' bidirectional search always finds
        // an overlapping path within max_d = (n + m + 1) / 2 steps.
        None
    }
}
