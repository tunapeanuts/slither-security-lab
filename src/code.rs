//! Solidity source: syntax colours and the lines Slither points at.

use ratatui::style::{Color, Modifier, Style};
use std::collections::BTreeSet;

pub type Styled = Vec<(String, Style)>;

const KEYWORDS: &[&str] = &[
    "abstract",
    "anonymous",
    "as",
    "assembly",
    "break",
    "calldata",
    "catch",
    "constant",
    "constructor",
    "continue",
    "contract",
    "delete",
    "do",
    "else",
    "emit",
    "enum",
    "error",
    "event",
    "external",
    "fallback",
    "for",
    "function",
    "if",
    "immutable",
    "import",
    "indexed",
    "interface",
    "internal",
    "is",
    "library",
    "mapping",
    "memory",
    "modifier",
    "new",
    "override",
    "payable",
    "pragma",
    "private",
    "public",
    "pure",
    "receive",
    "return",
    "returns",
    "revert",
    "solidity",
    "storage",
    "struct",
    "try",
    "unchecked",
    "using",
    "view",
    "virtual",
    "while",
];

const GLOBALS: &[&str] = &[
    "abi",
    "block",
    "msg",
    "tx",
    "this",
    "require",
    "assert",
    "selfdestruct",
];

fn is_type(word: &str) -> bool {
    if matches!(
        word,
        "address" | "bool" | "string" | "bytes" | "uint" | "int"
    ) {
        return true;
    }
    ["uint", "int", "bytes"].iter().any(|prefix| {
        word.strip_prefix(prefix)
            .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|ch| ch.is_ascii_digit()))
    })
}

fn word_style(word: &str) -> Style {
    if KEYWORDS.contains(&word) {
        Style::default().fg(Color::Magenta)
    } else if is_type(word) {
        Style::default().fg(Color::Cyan)
    } else if GLOBALS.contains(&word) {
        Style::default().fg(Color::Yellow)
    } else if word.chars().next().is_some_and(|ch| ch.is_ascii_digit()) {
        Style::default().fg(Color::LightMagenta)
    } else {
        Style::default()
    }
}

fn push(runs: &mut Styled, text: String, style: Style) {
    match runs.last_mut() {
        Some((last, last_style)) if *last_style == style => last.push_str(&text),
        _ => runs.push((text, style)),
    }
}

/// Colours Solidity source line by line. Block comments may span lines.
pub fn highlight(lines: &[String]) -> Vec<Styled> {
    let comment = Style::default()
        .fg(Color::DarkGray)
        .add_modifier(Modifier::ITALIC);
    let string = Style::default().fg(Color::Green);
    let mut in_block_comment = false;
    lines
        .iter()
        .map(|line| {
            let chars: Vec<char> = line.chars().collect();
            let mut runs = Styled::new();
            let mut index = 0;
            while index < chars.len() {
                let rest = &chars[index..];
                if in_block_comment {
                    let end = (index..chars.len().saturating_sub(1))
                        .find(|&at| chars[at] == '*' && chars[at + 1] == '/')
                        .map(|at| at + 2);
                    let stop = end.unwrap_or(chars.len());
                    push(&mut runs, chars[index..stop].iter().collect(), comment);
                    in_block_comment = end.is_none();
                    index = stop;
                } else if rest.starts_with(&['/', '/']) {
                    push(&mut runs, rest.iter().collect(), comment);
                    index = chars.len();
                } else if rest.starts_with(&['/', '*']) {
                    in_block_comment = true;
                    push(&mut runs, "/*".to_owned(), comment);
                    index += 2;
                } else if chars[index] == '"' || chars[index] == '\'' {
                    let quote = chars[index];
                    let mut end = index + 1;
                    while end < chars.len() && chars[end] != quote {
                        end += if chars[end] == '\\' { 2 } else { 1 };
                    }
                    let end = (end + 1).min(chars.len());
                    push(&mut runs, chars[index..end].iter().collect(), string);
                    index = end;
                } else if chars[index].is_alphanumeric() || chars[index] == '_' {
                    let end = (index..chars.len())
                        .find(|&at| !(chars[at].is_alphanumeric() || chars[at] == '_'))
                        .unwrap_or(chars.len());
                    let word: String = chars[index..end].iter().collect();
                    let style = word_style(&word);
                    push(&mut runs, word, style);
                    index = end;
                } else {
                    push(&mut runs, chars[index].to_string(), Style::default());
                    index += 1;
                }
            }
            runs
        })
        .collect()
}

/// How a source line relates to the latest Slither findings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    None,
    /// Inside a range such as `#11-17`, usually the whole function.
    Range,
    /// Named on its own, such as `#14`: the statement at fault.
    Exact,
}

/// The lines of one file that Slither's output refers to as `file.sol#N`.
#[derive(Default, Debug)]
pub struct Marks {
    exact: BTreeSet<usize>,
    ranges: Vec<(usize, usize)>,
}

impl Marks {
    pub fn parse(output: &str, filename: &str) -> Self {
        let mut marks = Self::default();
        let needle = format!("{filename}#");
        let mut rest = output;
        while let Some(found) = rest.find(&needle) {
            let preceded = rest[..found]
                .chars()
                .next_back()
                .is_some_and(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-' | '.'));
            rest = &rest[found + needle.len()..];
            if preceded {
                continue;
            }
            let number = |text: &str| {
                let digits: String = text.chars().take_while(char::is_ascii_digit).collect();
                digits
                    .parse::<usize>()
                    .ok()
                    .map(|value| (value, digits.len()))
            };
            let Some((start, length)) = number(rest) else {
                continue;
            };
            let end = rest[length..]
                .strip_prefix('-')
                .and_then(number)
                .map_or(start, |(end, _)| end);
            if end > start {
                marks.ranges.push((start, end));
            } else {
                marks.exact.insert(start);
            }
        }
        marks
    }

    /// `line` counts from 1.
    pub fn get(&self, line: usize) -> Mark {
        if self.exact.contains(&line) {
            Mark::Exact
        } else if self
            .ranges
            .iter()
            .any(|(start, end)| (*start..=*end).contains(&line))
        {
            Mark::Range
        } else {
            Mark::None
        }
    }

    pub fn is_empty(&self) -> bool {
        self.exact.is_empty() && self.ranges.is_empty()
    }

    /// The statements named on their own, or else the start of each range.
    pub fn points(&self) -> Vec<usize> {
        if self.exact.is_empty() {
            let mut starts: Vec<usize> = self.ranges.iter().map(|(start, _)| *start).collect();
            starts.sort_unstable();
            starts.dedup();
            starts
        } else {
            self.exact.iter().copied().collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_lines_slither_points_at() {
        let output = "\
Reentrancy in EtherVault.withdraw() (vulnerable.sol#11-17):
\t- (sent) = address(msg.sender).call{value: amount}() (vulnerable.sol#14)
\t- balances[msg.sender] = 0 (vulnerable.sol#16)
other (notvulnerable.sol#3) (fixed.sol#5)";
        let marks = Marks::parse(output, "vulnerable.sol");
        assert_eq!(marks.get(14), Mark::Exact);
        assert_eq!(marks.get(12), Mark::Range);
        assert_eq!(marks.get(3), Mark::None);
        assert_eq!(marks.get(5), Mark::None);
        assert_eq!(marks.points(), [14, 16]);
    }

    #[test]
    fn colours_keywords_strings_and_comments() {
        let lines = vec![
            "require(tx.origin == owner, \"owner only\"); // check".to_owned(),
            "/* a".to_owned(),
            "b */ uint256 x;".to_owned(),
        ];
        let styled = highlight(&lines);
        let style_of = |line: usize, text: &str| {
            styled[line]
                .iter()
                .find(|(run, _)| run == text)
                .map(|(_, style)| *style)
        };
        assert_eq!(style_of(0, "tx").unwrap().fg, Some(Color::Yellow));
        assert_eq!(
            style_of(0, "\"owner only\"").unwrap().fg,
            Some(Color::Green)
        );
        assert_eq!(style_of(0, "// check").unwrap().fg, Some(Color::DarkGray));
        assert_eq!(style_of(2, "b */").unwrap().fg, Some(Color::DarkGray));
        assert_eq!(style_of(2, "uint256").unwrap().fg, Some(Color::Cyan));
    }
}
