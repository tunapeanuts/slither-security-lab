//! Turns command output into terminal rows: ANSI colours, wrapping by
//! character as a terminal does, and tables reflowed to the pane width.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub type Run = (String, Style);

/// Writes bidirectional control characters, which reorder how the text
/// around them is shown, as visible `<U+202E>` marks instead.
pub fn reveal_hidden(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        if matches!(ch, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        {
            out.push_str(&format!("<U+{:04X}>", u32::from(ch)));
        } else {
            out.push(ch);
        }
    }
    out
}

/// Rows of terminal cells being filled left to right.
struct Rows {
    width: usize,
    rows: Vec<Vec<Span<'static>>>,
    column: usize,
    /// Keep Japanese closing punctuation off the start of a row.
    kinsoku: bool,
}

/// Characters that Japanese typesetting never starts a line with.
fn never_starts_a_line(text: &str) -> bool {
    text.chars()
        .next()
        .is_some_and(|ch| "、。，．）」』】〉》！？：；ー…".contains(ch))
}

impl Rows {
    /// Places `text`, which takes `cells` columns, and returns where it starts.
    fn put(&mut self, text: String, cells: usize, style: Style) -> (usize, usize) {
        if self.column + cells > self.width {
            // Carry the previous character down with the punctuation, as Japanese text does.
            let carried = if self.kinsoku && never_starts_a_line(&text) {
                self.take_last_char()
            } else {
                None
            };
            self.rows.push(Vec::new());
            self.column = 0;
            if let Some((ch, style)) = carried {
                self.put(ch.to_string(), ch.width().unwrap_or(0), style);
            }
        }
        let row = self.rows.len() - 1;
        let placed = (row, self.column);
        match self.rows[row].last_mut() {
            Some(span) if span.style == style => span.content.to_mut().push_str(&text),
            _ => self.rows[row].push(Span::styled(text, style)),
        }
        self.column += cells;
        placed
    }

    /// Drops the spaces at the end of the current row.
    fn trim_end(&mut self) {
        let Some(row) = self.rows.last_mut() else {
            return;
        };
        while let Some(span) = row.last_mut() {
            let kept = span.content.trim_end_matches(' ').len();
            self.column -= span.content.len() - kept;
            if kept == 0 {
                row.pop();
            } else {
                span.content.to_mut().truncate(kept);
                break;
            }
        }
    }

    fn take_last_char(&mut self) -> Option<(char, Style)> {
        let row = self.rows.last_mut()?;
        // A row of one character keeps it: carrying it would leave the row empty.
        let chars: usize = row.iter().map(|span| span.content.chars().count()).sum();
        if chars < 2 {
            return None;
        }
        let span = row.last_mut()?;
        let style = span.style;
        let mut content = span.content.to_string();
        let ch = content.pop()?;
        if content.is_empty() {
            row.pop();
        } else {
            span.content = content.into();
        }
        self.column -= ch.width().unwrap_or(0);
        Some((ch, style))
    }

    /// The position where the next character would go.
    fn next_position(&mut self) -> (usize, usize) {
        if self.column >= self.width {
            self.rows.push(Vec::new());
            self.column = 0;
        }
        (self.rows.len() - 1, self.column)
    }
}

/// Wraps styled text at `width` columns the way a terminal does: by character,
/// not by word. Tabs advance to the next multiple of four. When `cursor` is a
/// character index, also returns the row and column where it lands.
pub fn wrap(
    segments: &[(&str, Style)],
    width: usize,
    cursor: Option<usize>,
) -> (Vec<Line<'static>>, Option<(usize, usize)>) {
    let mut rows = Rows {
        width: width.max(1),
        rows: vec![Vec::new()],
        column: 0,
        kinsoku: cursor.is_none(),
    };
    let mut position = None;
    let mut index = 0;
    for (text, style) in segments {
        for ch in text.chars() {
            let placed = match ch {
                '\t' => {
                    let cells = 4 - rows.column % 4;
                    Some(rows.put(" ".repeat(cells), cells, *style))
                }
                ch => match ch.width() {
                    Some(cells) if cells > 0 => Some(rows.put(ch.to_string(), cells, *style)),
                    _ => None,
                },
            };
            if cursor == Some(index) {
                position = Some(placed.unwrap_or_else(|| rows.next_position()));
            }
            index += 1;
        }
    }
    if cursor.is_some_and(|cursor| cursor >= index) {
        position = Some(rows.next_position());
    }
    (rows.rows.into_iter().map(Line::from).collect(), position)
}

/// Wraps prose for the current language: at spaces in English, by character
/// (keeping Japanese punctuation off the start of a row) in Japanese.
pub fn wrap_prose(segments: &[(&str, Style)], width: usize) -> Vec<Line<'static>> {
    match crate::i18n::lang() {
        crate::i18n::Lang::En => {
            let runs: Vec<Run> = segments
                .iter()
                .map(|(text, style)| ((*text).to_owned(), *style))
                .collect();
            wrap_words(&runs, width)
        }
        crate::i18n::Lang::Ja => wrap_japanese(segments, width),
    }
}

/// Wraps Japanese prose by character, but moves a run of ASCII letters,
/// digits and symbols, such as a detector name or a command, to the next row
/// whole when it does not fit at the end of this one. Punctuation that
/// follows the run goes with it.
fn wrap_japanese(segments: &[(&str, Style)], width: usize) -> Vec<Line<'static>> {
    let width = width.max(1);
    let chars: Vec<(char, Style)> = segments
        .iter()
        .flat_map(|(text, style)| text.chars().map(move |ch| (ch, *style)))
        .collect();
    let mut rows = Rows {
        width,
        rows: vec![Vec::new()],
        column: 0,
        kinsoku: true,
    };
    let mut index = 0;
    while index < chars.len() {
        let (ch, style) = chars[index];
        if ch.is_ascii_graphic() {
            let mut end = index;
            while end < chars.len() && chars[end].0.is_ascii_graphic() {
                end += 1;
            }
            while end < chars.len() && never_starts_a_line(&chars[end].0.to_string()) {
                end += 1;
            }
            let cells: usize = chars[index..end]
                .iter()
                .map(|(ch, _)| ch.width().unwrap_or(0))
                .sum();
            if rows.column > 0 && rows.column + cells > width && cells <= width {
                rows.trim_end();
                rows.rows.push(Vec::new());
                rows.column = 0;
            }
            for &(ch, style) in &chars[index..end] {
                rows.put(ch.to_string(), ch.width().unwrap_or(0), style);
            }
            index = end;
            continue;
        }
        let wrapped_row_start = rows.column == 0 && rows.rows.len() > 1;
        match ch {
            // A space at the edge would only push the next word along.
            ' ' if wrapped_row_start || rows.column + 1 > width => {}
            '\t' => {
                let cells = 4 - rows.column % 4;
                rows.put(" ".repeat(cells), cells, style);
            }
            ch => {
                if let Some(cells) = ch.width().filter(|&cells| cells > 0) {
                    rows.put(ch.to_string(), cells, style);
                }
            }
        }
        index += 1;
    }
    rows.rows.into_iter().map(Line::from).collect()
}

/// Wraps text that uses one style.
pub fn wrap_plain(text: &str, style: Style, width: usize) -> Vec<Line<'static>> {
    wrap(&[(text, style)], width, None).0
}

fn wrap_runs(runs: &[Run], width: usize) -> Vec<Line<'static>> {
    let segments: Vec<(&str, Style)> = runs
        .iter()
        .map(|(text, style)| (text.as_str(), *style))
        .collect();
    wrap(&segments, width, None).0
}

fn ansi_color(code: u16) -> Color {
    [
        Color::Black,
        Color::Red,
        Color::Green,
        Color::Yellow,
        Color::Blue,
        Color::Magenta,
        Color::Cyan,
        Color::Gray,
    ][usize::from(code % 10)]
}

fn bright_color(code: u16) -> Color {
    [
        Color::DarkGray,
        Color::LightRed,
        Color::LightGreen,
        Color::LightYellow,
        Color::LightBlue,
        Color::LightMagenta,
        Color::LightCyan,
        Color::White,
    ][usize::from(code % 10)]
}

/// Applies one SGR sequence such as `1;91` to `style`.
fn apply_sgr(style: Style, params: &str) -> Style {
    let codes: Vec<u16> = params
        .split(';')
        .map(|code| code.parse().unwrap_or(0))
        .collect();
    let mut style = style;
    let mut index = 0;
    while index < codes.len() {
        let code = codes[index];
        style = match code {
            0 => Style::default(),
            1 => style.add_modifier(Modifier::BOLD),
            2 => style.add_modifier(Modifier::DIM),
            3 => style.add_modifier(Modifier::ITALIC),
            4 => style.add_modifier(Modifier::UNDERLINED),
            22 => style.remove_modifier(Modifier::BOLD | Modifier::DIM),
            23 => style.remove_modifier(Modifier::ITALIC),
            24 => style.remove_modifier(Modifier::UNDERLINED),
            30..=37 => style.fg(ansi_color(code)),
            39 => style.fg(Color::Reset),
            40..=47 => style.bg(ansi_color(code)),
            49 => style.bg(Color::Reset),
            90..=97 => style.fg(bright_color(code)),
            100..=107 => style.bg(bright_color(code)),
            38 | 48 => {
                let color = match codes.get(index + 1) {
                    Some(5) => {
                        let value = codes.get(index + 2).copied().unwrap_or(0);
                        index += 2;
                        Color::Indexed(u8::try_from(value).unwrap_or(0))
                    }
                    Some(2) => {
                        let channel = |offset| {
                            u8::try_from(codes.get(index + offset).copied().unwrap_or(0))
                                .unwrap_or(0)
                        };
                        let color = Color::Rgb(channel(2), channel(3), channel(4));
                        index += 4;
                        color
                    }
                    _ => Color::Reset,
                };
                if code == 38 {
                    style.fg(color)
                } else {
                    style.bg(color)
                }
            }
            _ => style,
        };
        index += 1;
    }
    style
}

/// Splits output into lines of styled runs, following SGR colour codes
/// across line ends and dropping every other escape sequence.
pub fn parse_ansi(raw: &str) -> Vec<Vec<Run>> {
    let mut lines = vec![Vec::new()];
    let mut style = Style::default();
    let mut text = String::new();
    let flush = |lines: &mut Vec<Vec<Run>>, text: &mut String, style: Style| {
        if !text.is_empty() {
            lines
                .last_mut()
                .expect("there is always a line")
                .push((std::mem::take(text), style));
        }
    };
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\u{1b}' => {
                flush(&mut lines, &mut text, style);
                if chars.peek() == Some(&'[') {
                    chars.next();
                    let mut params = String::new();
                    for next in chars.by_ref() {
                        if ('\u{40}'..='\u{7e}').contains(&next) {
                            if next == 'm' {
                                style = apply_sgr(style, &params);
                            }
                            break;
                        }
                        params.push(next);
                    }
                } else {
                    chars.next();
                }
            }
            '\n' => {
                flush(&mut lines, &mut text, style);
                lines.push(Vec::new());
            }
            '\r' => {}
            ch => text.push(ch),
        }
    }
    flush(&mut lines, &mut text, style);
    if lines.last().is_some_and(Vec::is_empty) {
        lines.pop();
    }
    lines
}

fn plain(runs: &[Run]) -> String {
    runs.iter().map(|(text, _)| text.as_str()).collect()
}

fn is_border(text: &str) -> bool {
    text.len() > 2
        && text.starts_with('+')
        && text.ends_with('+')
        && text.chars().all(|ch| matches!(ch, '+' | '-' | '='))
}

fn is_row(text: &str) -> bool {
    text.len() >= 2 && text.starts_with('|') && text.ends_with('|')
}

/// Splits text into lines of at most `width` columns, breaking at spaces.
fn word_wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let mut line = String::new();
    for word in text.split(' ').filter(|word| !word.is_empty()) {
        let needed = if line.is_empty() {
            word.width()
        } else {
            line.width() + 1 + word.width()
        };
        if needed > width && !line.is_empty() {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        for ch in word.chars() {
            if line.width() + ch.width().unwrap_or(0) > width {
                lines.push(std::mem::take(&mut line));
            }
            line.push(ch);
        }
    }
    if !line.is_empty() || lines.is_empty() {
        lines.push(line);
    }
    lines
}

pub(crate) fn severity_style(text: &str) -> Option<Style> {
    let color = match text {
        "High" => Color::Red,
        "Medium" => Color::Yellow,
        "Low" => Color::Green,
        "Informational" | "Optimization" => Color::DarkGray,
        _ => return None,
    };
    Some(Style::default().fg(color))
}

/// Lays out a table drawn with `+---+` and `| a | b |` as aligned columns
/// that fit `width`, wrapping the widest column. When that column would be
/// too narrow to read, it moves under each row instead, indented past the
/// first column. Returns `None` when neither fits.
fn reflow_table(
    header: &[Vec<String>],
    body: &[Vec<String>],
    width: usize,
) -> Option<Vec<Line<'static>>> {
    const GAP: usize = 2;
    const MIN_WRAPPED: usize = 24;
    let columns = header.iter().chain(body).map(Vec::len).max()?;
    let mut widths = vec![0; columns];
    for row in header.iter().chain(body) {
        for (index, cell) in row.iter().enumerate() {
            widths[index] = widths[index].max(cell.width());
        }
    }
    let total = widths.iter().sum::<usize>() + GAP * (columns - 1);
    let mut stacked = None;
    if total > width {
        let widest = (0..columns).max_by_key(|&index| widths[index])?;
        let others = total - widths[widest];
        if width >= others + MIN_WRAPPED {
            widths[widest] = width - others;
        } else if columns >= 3 && widest > 0 && others - GAP <= width {
            stacked = Some(widest);
            widths[widest] = width - (widths[0] + GAP);
        } else {
            return None;
        }
    }
    let visible: Vec<usize> = (0..columns)
        .filter(|index| Some(*index) != stacked)
        .collect();
    let numeric: Vec<bool> = (0..columns)
        .map(|index| {
            body.iter().all(|row| {
                row.get(index).is_some_and(|cell| {
                    !cell.is_empty() && cell.chars().all(|ch| ch.is_ascii_digit())
                })
            })
        })
        .collect();
    let check_column = header
        .first()
        .and_then(|row| row.iter().position(|cell| cell == "Check"));
    let cell_style = |row: &[String], index: usize, heading: bool| {
        if heading {
            Style::default().add_modifier(Modifier::BOLD)
        } else if Some(index) == check_column {
            Style::default().fg(Color::Cyan)
        } else {
            row.get(index)
                .and_then(|cell| severity_style(cell))
                .unwrap_or_default()
        }
    };

    let mut lines = Vec::new();
    let push_row = |lines: &mut Vec<Line<'static>>, row: &[String], heading: bool| {
        let cells: Vec<Vec<String>> = visible
            .iter()
            .map(|&index| word_wrap(row.get(index).map_or("", String::as_str), widths[index]))
            .collect();
        let height = cells.iter().map(Vec::len).max().unwrap_or(1);
        for line_index in 0..height {
            let mut spans = Vec::new();
            for (position, &index) in visible.iter().enumerate() {
                let text = cells[position].get(line_index).map_or("", String::as_str);
                let padding = " ".repeat(widths[index].saturating_sub(text.width()));
                let content = if numeric[index] && !heading {
                    format!("{padding}{text}")
                } else {
                    format!("{text}{padding}")
                };
                spans.push(Span::styled(content, cell_style(row, index, heading)));
                if position + 1 < visible.len() {
                    spans.push(Span::raw(" ".repeat(GAP)));
                }
            }
            lines.push(Line::from(spans));
        }
        if let Some(index) = stacked {
            let indent = " ".repeat(widths[0] + GAP);
            let style = if heading {
                Style::default().add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            for text in word_wrap(row.get(index).map_or("", String::as_str), widths[index]) {
                lines.push(Line::from(vec![
                    Span::raw(indent.clone()),
                    Span::styled(text, style),
                ]));
            }
        }
    };
    for row in header {
        push_row(&mut lines, row, true);
    }
    if !header.is_empty() {
        let rule: Vec<String> = visible
            .iter()
            .map(|&index| "─".repeat(widths[index]))
            .collect();
        lines.push(Line::styled(
            rule.join(&" ".repeat(GAP)),
            Style::default().fg(Color::DarkGray),
        ));
    }
    for row in body {
        push_row(&mut lines, row, false);
    }
    Some(lines)
}

/// Wraps one line of prose at spaces. Continuation rows keep the line's
/// indentation; a word longer than a row is split by character.
fn wrap_words(runs: &[Run], width: usize) -> Vec<Line<'static>> {
    let width = width.max(1);
    // Each word is a list of styled pieces, with the spaces in front of it.
    let mut words: Vec<(usize, Vec<Run>)> = Vec::new();
    let mut spaces = 0;
    let mut word: Vec<Run> = Vec::new();
    for (text, style) in runs {
        for ch in text.chars() {
            if ch == ' ' {
                if !word.is_empty() {
                    words.push((spaces, std::mem::take(&mut word)));
                    spaces = 0;
                }
                spaces += 1;
            } else {
                match word.last_mut() {
                    Some((piece, piece_style)) if piece_style == style => piece.push(ch),
                    _ => word.push((ch.to_string(), *style)),
                }
            }
        }
    }
    if !word.is_empty() {
        words.push((spaces, word));
    }
    let indent = words
        .first()
        .map_or(0, |(spaces, _)| *spaces)
        .min(width / 2);

    let mut rows = Rows {
        width,
        rows: vec![Vec::new()],
        column: 0,
        kinsoku: true,
    };
    for (index, (spaces, pieces)) in words.into_iter().enumerate() {
        let cells: usize = pieces.iter().map(|(text, _)| text.width()).sum();
        let spaces = if index > 0 && rows.column + spaces + cells > width {
            rows.rows.push(Vec::new());
            rows.column = 0;
            indent
        } else {
            spaces
        };
        if spaces > 0 {
            rows.put(" ".repeat(spaces), spaces, Style::default());
        }
        for (text, style) in pieces {
            for ch in text.chars() {
                rows.put(ch.to_string(), ch.width().unwrap_or(0), style);
            }
        }
    }
    rows.rows.into_iter().map(Line::from).collect()
}

/// Renders prose such as detector documentation, wrapping at spaces.
pub fn render_prose(raw: &str, width: usize) -> Vec<Line<'static>> {
    parse_ansi(raw)
        .iter()
        .flat_map(|runs| wrap_words(runs, width))
        .collect()
}

/// Renders raw command output as rows that fit `width` columns.
pub fn render(raw: &str, width: usize) -> Vec<Line<'static>> {
    let lines = parse_ansi(raw);
    let texts: Vec<String> = lines.iter().map(|runs| plain(runs)).collect();
    let mut rows = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        if is_border(texts[index].trim_end()) {
            let end = (index..lines.len())
                .find(|&next| {
                    let text = texts[next].trim_end();
                    !is_border(text) && !is_row(text)
                })
                .unwrap_or(lines.len());
            let mut header = Vec::new();
            let mut body = Vec::new();
            let mut borders = 0;
            for text in &texts[index..end] {
                let text = text.trim_end();
                if is_border(text) {
                    borders += 1;
                    continue;
                }
                let cells = text[1..text.len() - 1]
                    .split('|')
                    .map(|cell| cell.trim().to_owned())
                    .collect();
                if borders == 1 { &mut header } else { &mut body }.push(cells);
            }
            if let Some(table) = reflow_table(&header, &body, width) {
                rows.extend(table);
                index = end;
                continue;
            }
        }
        rows.extend(wrap_runs(&lines[index], width));
        index += 1;
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(lines: &[Line]) -> Vec<String> {
        lines.iter().map(|line| line.to_string()).collect()
    }

    #[test]
    fn wraps_by_character_like_a_terminal() {
        let (lines, _) = wrap(
            &[("$ ", Style::default()), ("abcdefg", Style::default())],
            4,
            None,
        );
        assert_eq!(text(&lines), ["$ ab", "cdef", "g"]);
    }

    #[test]
    fn wide_characters_do_not_split_across_rows() {
        assert_eq!(
            text(&wrap_plain("aあい", Style::default(), 4)),
            ["aあ", "い"]
        );
    }

    #[test]
    fn cursor_moves_to_the_next_row_at_the_edge() {
        let segments = [("$ ", Style::default()), ("ab", Style::default())];
        let (lines, cursor) = wrap(&segments, 4, Some(4));
        assert_eq!(text(&lines), ["$ ab", ""]);
        assert_eq!(cursor, Some((1, 0)));
        let (_, cursor) = wrap(&segments, 4, Some(3));
        assert_eq!(cursor, Some((0, 3)));
    }

    #[test]
    fn punctuation_never_starts_a_row() {
        assert_eq!(
            text(&wrap_plain("あいう。", Style::default(), 6)),
            ["あい", "う。"]
        );
        assert_eq!(
            text(&wrap_plain("。。。", Style::default(), 2)),
            ["。", "。", "。"]
        );
    }

    #[test]
    fn japanese_prose_keeps_ascii_words_whole() {
        let wrapped =
            |prose: &str, width: usize| text(&wrap_japanese(&[(prose, Style::default())], width));
        assert_eq!(
            wrapped("あいう detector で調べる", 12),
            ["あいう", "detector で", "調べる"]
        );
        assert_eq!(
            wrapped("あいうえお detector。", 12),
            ["あいうえお", "detector。"]
        );
        assert_eq!(wrapped("あいう abc", 6), ["あいう", "abc"]);
        assert_eq!(wrapped("あ abcdefghijkl", 6), ["あ abc", "defghi", "jkl"]);
    }

    #[test]
    fn prose_wraps_at_spaces_and_keeps_its_indent() {
        let rows = text(&render_prose("  one two three\n\nfour", 9));
        assert_eq!(rows, ["  one two", "  three", "", "four"]);
        let rows = text(&render_prose("abcdefghij", 4));
        assert_eq!(rows, ["abcd", "efgh", "ij"]);
    }

    #[test]
    fn tabs_expand_to_spaces() {
        assert_eq!(
            text(&wrap_plain("\t- x", Style::default(), 20)),
            ["    - x"]
        );
    }

    #[test]
    fn colours_carry_across_lines_until_reset() {
        let lines = parse_ansi("\u{1b}[91m\nReentrancy\n\tcall\u{1b}[0m\ndone\n");
        assert_eq!(lines.len(), 4);
        assert_eq!(
            lines[1][0],
            (
                "Reentrancy".to_owned(),
                Style::default().fg(Color::LightRed)
            )
        );
        assert_eq!(lines[2][0].1.fg, Some(Color::LightRed));
        assert_eq!(lines[3][0], ("done".to_owned(), Style::default()));
    }

    #[test]
    fn tables_are_reflowed_to_fit() {
        let raw = "\
+-----+-----------+---------------------------------+--------+
| Num |   Check   |         What it Detects         | Impact |
+-----+-----------+---------------------------------+--------+
|  1  | tx-origin | Dangerous usage of tx.origin    |  High  |
|  12 | shadowing | State variables shadowing       |  Low   |
+-----+-----------+---------------------------------+--------+
";
        let rows = text(&render(raw, 50));
        assert_eq!(
            rows,
            [
                "Num  Check      What it Detects             Impact",
                "───  ─────────  ──────────────────────────  ──────",
                "  1  tx-origin  Dangerous usage of          High  ",
                "                tx.origin                         ",
                " 12  shadowing  State variables shadowing   Low   ",
            ]
        );
    }

    #[test]
    fn narrow_tables_move_the_widest_column_under_each_row() {
        let raw = "\
+-----+-----------+---------------------------------+--------+
| Num |   Check   |         What it Detects         | Impact |
+-----+-----------+---------------------------------+--------+
|  1  | tx-origin | Dangerous usage of tx.origin    |  High  |
|  12 | shadowing | State variables shadowing       |  Low   |
+-----+-----------+---------------------------------+--------+
";
        let rows = text(&render(raw, 40));
        assert_eq!(
            rows,
            [
                "Num  Check      Impact",
                "     What it Detects",
                "───  ─────────  ──────",
                "  1  tx-origin  High  ",
                "     Dangerous usage of tx.origin",
                " 12  shadowing  Low   ",
                "     State variables shadowing",
            ]
        );
    }

    #[test]
    fn too_narrow_tables_fall_back_to_wrapping() {
        let raw = "+----+----------------------+\n| a  | a long description   |\n+----+----------------------+\n";
        let rows = text(&render(raw, 10));
        assert!(rows[0].starts_with("+----"), "{rows:?}");
        assert!(rows.iter().all(|row| row.chars().count() <= 10));
    }

    #[test]
    fn bidi_controls_are_shown() {
        assert_eq!(reveal_hidden("a\u{202e}b\u{202d}c"), "a<U+202E>b<U+202D>c");
        assert_eq!(reveal_hidden("日本語 ok"), "日本語 ok");
    }
}
