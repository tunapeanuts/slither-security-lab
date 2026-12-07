//! The official detector documentation that ships with Slither, as shown by
//! `help DETECTOR`. It is the same text as the Slither wiki.

use crate::code;
use crate::output::severity_style;
use ratatui::style::{Color, Modifier, Style};
use serde::Deserialize;
use std::process::{Command, Stdio};

#[derive(Clone, Deserialize)]
pub struct Detector {
    pub check: String,
    pub title: String,
    pub impact: String,
    pub confidence: String,
    pub wiki_url: String,
    pub description: String,
    pub exploit_scenario: String,
    pub recommendation: String,
}

/// Reads every detector's documentation from the installed Slither.
pub fn load() -> Result<Vec<Detector>, String> {
    let output = Command::new("slither")
        .arg("--list-detectors-json")
        .stdin(Stdio::null())
        .output()
        .map_err(|_| {
            t!(
                "slither was not found, so the detector documentation is unavailable.",
                "slither が見つからないため、detector の説明を読めません。"
            )
            .to_owned()
        })?;
    serde_json::from_slice(&output.stdout).map_err(|_| {
        t!(
            "Cannot read the output of slither --list-detectors-json.",
            "slither --list-detectors-json の結果を読めません。"
        )
        .to_owned()
    })
}

/// Finds `name`, or else the detectors whose name or title mentions it.
pub fn find<'a>(detectors: &'a [Detector], name: &str) -> Result<&'a Detector, Vec<&'a str>> {
    if let Some(detector) = detectors.iter().find(|detector| detector.check == name) {
        return Ok(detector);
    }
    let needle = name.to_lowercase();
    let similar = detectors
        .iter()
        .filter(|detector| {
            detector.check.contains(&needle) || detector.title.to_lowercase().contains(&needle)
        })
        .map(|detector| detector.check.as_str())
        .collect();
    Err(similar)
}

fn color_code(color: Color, background: bool) -> String {
    let base = if background { 10 } else { 0 };
    let named = |code: u8| (code + base).to_string();
    match color {
        Color::Black => named(30),
        Color::Red => named(31),
        Color::Green => named(32),
        Color::Yellow => named(33),
        Color::Blue => named(34),
        Color::Magenta => named(35),
        Color::Cyan => named(36),
        Color::Gray => named(37),
        Color::DarkGray => named(90),
        Color::LightRed => named(91),
        Color::LightGreen => named(92),
        Color::LightYellow => named(93),
        Color::LightBlue => named(94),
        Color::LightMagenta => named(95),
        Color::LightCyan => named(96),
        Color::White => named(97),
        Color::Indexed(index) => format!("{};5;{index}", if background { 48 } else { 38 }),
        Color::Rgb(r, g, b) => format!("{};2;{r};{g};{b}", if background { 48 } else { 38 }),
        Color::Reset => named(39),
    }
}

/// Wraps `text` in the SGR codes for `style`, so the terminal pane shows it
/// the same way it shows coloured command output.
fn paint(text: &str, style: Style) -> String {
    let mut codes = Vec::new();
    for (modifier, code) in [
        (Modifier::BOLD, "1"),
        (Modifier::DIM, "2"),
        (Modifier::ITALIC, "3"),
        (Modifier::UNDERLINED, "4"),
    ] {
        if style.add_modifier.contains(modifier) {
            codes.push(code.to_owned());
        }
    }
    if let Some(color) = style.fg {
        codes.push(color_code(color, false));
    }
    if codes.is_empty() {
        text.to_owned()
    } else {
        format!("\u{1b}[{}m{text}\u{1b}[0m", codes.join(";"))
    }
}

/// Renders the inline Markdown of the wiki: `code` and [links](url).
fn inline(text: &str) -> String {
    let code_style = Style::default().fg(Color::Cyan);
    let mut out = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        let next = rest.find(['`', '[']).unwrap_or(rest.len());
        out.push_str(&rest[..next]);
        rest = &rest[next..];
        if let Some(after) = rest.strip_prefix('`') {
            let Some(end) = after.find('`') else {
                out.push_str(rest);
                break;
            };
            out.push_str(&paint(&after[..end], code_style));
            rest = &after[end + 1..];
        } else if let Some(after) = rest.strip_prefix('[') {
            let link = after.find("](").and_then(|middle| {
                let close = after[middle..].find(')')? + middle;
                Some((&after[..middle], &after[middle + 2..close], close))
            });
            match link {
                Some((label, url, close)) => {
                    out.push_str(&inline(label));
                    out.push_str(&paint(
                        &format!(" ({url})"),
                        Style::default().fg(Color::DarkGray),
                    ));
                    rest = &after[close + 1..];
                }
                None => {
                    out.push('[');
                    rest = after;
                }
            }
        }
    }
    out
}

/// Renders a wiki section: prose with inline Markdown, and ```solidity
/// blocks coloured and set off with a bar.
fn section(text: &str) -> String {
    let bar = paint("│ ", Style::default().fg(Color::DarkGray));
    let mut out = Vec::new();
    let mut block: Option<Vec<String>> = None;
    for line in text.trim_matches('\n').lines() {
        if line.trim_start().starts_with("```") {
            match block.take() {
                Some(lines) => {
                    let lines = dedent(&lines);
                    for runs in code::highlight(&lines) {
                        let painted: String = runs
                            .iter()
                            .map(|(text, style)| paint(text, *style))
                            .collect();
                        out.push(format!("{bar}{painted}"));
                    }
                }
                None => block = Some(Vec::new()),
            }
        } else if let Some(lines) = block.as_mut() {
            lines.push(line.replace('\t', "    "));
        } else {
            out.push(inline(line.trim_end()));
        }
    }
    if let Some(lines) = block {
        out.extend(lines.iter().map(|line| format!("{bar}{line}")));
    }
    out.join("\n")
}

/// Removes the indentation every non-blank line shares.
fn dedent(lines: &[String]) -> Vec<String> {
    let common = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    lines
        .iter()
        .map(|line| line.get(common..).unwrap_or("").to_owned())
        .collect()
}

/// The whole entry for one detector, as coloured text for the terminal pane.
pub fn render(detector: &Detector) -> String {
    let heading = Style::default()
        .fg(Color::Cyan)
        .add_modifier(Modifier::BOLD);
    let dim = Style::default().fg(Color::DarkGray);
    let mut parts = vec![
        format!(
            "{}  {}",
            paint(
                &detector.check,
                Style::default().add_modifier(Modifier::BOLD)
            ),
            inline(&detector.title)
        ),
        format!(
            "{} {}   {} {}",
            paint(t!("Impact", "影響度"), dim),
            paint(
                &detector.impact,
                severity_style(&detector.impact).unwrap_or_default()
            ),
            paint(t!("Confidence", "確信度"), dim),
            paint(
                &detector.confidence,
                severity_style(&detector.confidence).unwrap_or_default()
            ),
        ),
    ];
    for (title, body) in [
        (t!("Description", "説明"), &detector.description),
        (
            t!("Exploit scenario", "攻撃シナリオ"),
            &detector.exploit_scenario,
        ),
        (t!("Recommendation", "対策"), &detector.recommendation),
    ] {
        if !body.trim().is_empty() {
            parts.push(String::new());
            parts.push(paint(title, heading));
            parts.push(section(body));
        }
    }
    parts.push(String::new());
    parts.push(paint(&detector.wiki_url, dim));
    parts.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scan::strip_ansi;

    fn detector() -> Detector {
        Detector {
            check: "tx-origin".to_owned(),
            title: "Dangerous usage of `tx.origin`".to_owned(),
            impact: "Medium".to_owned(),
            confidence: "Medium".to_owned(),
            wiki_url: "https://example.org/wiki#tx-origin".to_owned(),
            description: "`tx.origin`-based protection can be abused.".to_owned(),
            exploit_scenario: "\n```solidity\n    function bug() {\n        require(tx.origin == owner);\n    }\n```\nBob calls Eve's contract.".to_owned(),
            recommendation: "See [the pattern](https://example.org/p).".to_owned(),
        }
    }

    #[test]
    fn renders_the_wiki_text_for_a_terminal() {
        let text = strip_ansi(&render(&detector()));
        assert_eq!(
            text,
            "\
tx-origin  Dangerous usage of tx.origin
Impact Medium   Confidence Medium

Description
tx.origin-based protection can be abused.

Exploit scenario
│ function bug() {
│     require(tx.origin == owner);
│ }
Bob calls Eve's contract.

Recommendation
See the pattern (https://example.org/p).

https://example.org/wiki#tx-origin"
        );
    }

    #[test]
    fn finds_by_name_or_suggests_similar_ones() {
        let detectors = vec![detector()];
        assert!(find(&detectors, "tx-origin").is_ok());
        assert_eq!(find(&detectors, "origin").err().unwrap(), ["tx-origin"]);
        assert_eq!(find(&detectors, "Dangerous").err().unwrap(), ["tx-origin"]);
        assert!(find(&detectors, "nothing").err().unwrap().is_empty());
    }

    #[test]
    fn styles_survive_the_round_trip_through_sgr() {
        let style = Style::default()
            .fg(Color::Magenta)
            .add_modifier(Modifier::BOLD);
        let lines = crate::output::parse_ansi(&paint("contract", style));
        assert_eq!(lines[0][0], ("contract".to_owned(), style));
    }
}
