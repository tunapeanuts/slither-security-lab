//! `diff`: the lines a learner changed in a challenge's working copy, in the
//! shape of `diff -u`, coloured for the terminal pane.

const CONTEXT: usize = 2;
const RED: &str = "\u{1b}[31m";
const GREEN: &str = "\u{1b}[32m";
const CYAN: &str = "\u{1b}[36m";
const RESET: &str = "\u{1b}[0m";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Op {
    Same,
    Removed,
    Added,
}

/// Each line of `old` and `new` with what happened to it, from the longest
/// common subsequence. Challenge files are short, so the quadratic table is
/// fine.
fn ops<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<(Op, &'a str, usize)> {
    let (n, m) = (old.len(), new.len());
    let mut table = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            table[i][j] = if old[i] == new[j] {
                table[i + 1][j + 1] + 1
            } else {
                table[i + 1][j].max(table[i][j + 1])
            };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while i < n || j < m {
        if i < n && j < m && old[i] == new[j] {
            out.push((Op::Same, old[i], j + 1));
            i += 1;
            j += 1;
        } else if i < n && (j == m || table[i + 1][j] >= table[i][j + 1]) {
            // Removed lines come before the added ones, as in diff -u.
            out.push((Op::Removed, old[i], j + 1));
            i += 1;
        } else {
            out.push((Op::Added, new[j], j + 1));
            j += 1;
        }
    }
    out
}

/// The changes from `old` to `new` with a little context around each, or an
/// empty string when they are the same.
pub fn unified(old: &str, new: &str) -> String {
    let old: Vec<&str> = old.lines().collect();
    let new: Vec<&str> = new.lines().collect();
    let ops = ops(&old, &new);
    let changed: Vec<usize> = (0..ops.len()).filter(|&k| ops[k].0 != Op::Same).collect();
    if changed.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    let mut k = 0;
    while k < changed.len() {
        // Gather changes whose context overlaps into one hunk.
        let start = changed[k].saturating_sub(CONTEXT);
        let mut end = changed[k];
        while k < changed.len() && changed[k] <= end + 2 * CONTEXT + 1 {
            end = changed[k];
            k += 1;
        }
        let end = (end + CONTEXT + 1).min(ops.len());
        let line = ops[start].2;
        out.push_str(&format!("{CYAN}@@ {} {line} @@{RESET}\n", t!("line", "行")));
        for (op, text, _) in &ops[start..end] {
            match op {
                Op::Same => out.push_str(&format!("  {text}\n")),
                Op::Removed => out.push_str(&format!("{RED}- {text}{RESET}\n")),
                Op::Added => out.push_str(&format!("{GREEN}+ {text}{RESET}\n")),
            }
        }
    }
    out.trim_end().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(text: &str) -> String {
        crate::scan::strip_ansi(text)
    }

    #[test]
    fn same_text_has_no_diff() {
        assert_eq!(unified("a\nb\n", "a\nb\n"), "");
    }

    #[test]
    fn shows_removed_and_added_lines_with_context() {
        let old = "1\n2\n3\n4\n5\n6\n7\n8\n9\n";
        let new = "1\n2\n3\n4\nfive\n6\n7\n8\n9\n";
        assert_eq!(
            plain(&unified(old, new)),
            "@@ line 3 @@\n  3\n  4\n- 5\n+ five\n  6\n  7"
        );
    }

    #[test]
    fn far_apart_changes_get_their_own_hunks() {
        let old: String = (1..=20).map(|n| format!("{n}\n")).collect();
        let new: String = (1..=20)
            .map(|n| match n {
                2 => "two\n".to_owned(),
                18 => "eighteen\n".to_owned(),
                n => format!("{n}\n"),
            })
            .collect();
        let diff = plain(&unified(&old, &new));
        assert_eq!(diff.matches("@@ line").count(), 2, "{diff}");
    }
}
