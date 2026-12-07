use crate::code::{Mark, Marks};
use crate::model::{Expected, Phase, Step};
use crate::output::{self, wrap, wrap_plain};
use crate::scan::TIMEOUT;
use crate::{App, Scroll, SourceView, Status, TerminalView};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Position, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, BorderType, Paragraph};
use std::time::Duration;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub const OPENING_ANIMATION: Duration = Duration::from_millis(1300);
const MIN_WIDTH: u16 = 60;
const MIN_HEIGHT: u16 = 16;
/// Below this width the code pane gives way to the terminal; F2 still opens it.
const SPLIT_WIDTH: u16 = 100;

const ACCENT: Color = Color::Cyan;
const DIM: Color = Color::DarkGray;
const SPINNER: [&str; 10] = ["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"];

fn fg(color: Color) -> Style {
    Style::default().fg(color)
}

fn bold() -> Style {
    Style::default().add_modifier(Modifier::BOLD)
}

fn spinner(elapsed: Duration) -> &'static str {
    SPINNER[(elapsed.as_millis() / 80) as usize % SPINNER.len()]
}

fn pane(title: Line<'static>, border: Color) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(fg(border))
        .title_top(title)
}

/// Key hints such as "help commands", with the key in bold.
fn hints(pairs: &[(&str, &str)]) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    for (index, (key, label)) in pairs.iter().enumerate() {
        if index > 0 {
            spans.push(Span::raw("   "));
        }
        spans.push(Span::styled((*key).to_owned(), bold()));
        spans.push(Span::styled(format!(" {label}"), fg(DIM)));
    }
    spans
}

fn spans_width(spans: &[Span]) -> u16 {
    spans.iter().map(Span::width).sum::<usize>() as u16
}

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    app.code_area.set(None);
    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        let (width, height) = (area.width, area.height);
        let message = t!(
            format!(
                "Make the terminal at least {MIN_WIDTH}×{MIN_HEIGHT} (now {width}×{height})\nCtrl+D quits"
            ),
            format!(
                "ターミナルを {MIN_WIDTH}×{MIN_HEIGHT} 以上に広げてください（いまは {width}×{height}）\nCtrl+D で終了"
            )
        );
        let middle = Rect::new(
            area.x,
            area.y + area.height / 2,
            area.width,
            2.min(area.height),
        );
        frame.render_widget(Paragraph::new(message).alignment(Alignment::Center), middle);
        return;
    }
    if let Some(opened) = app.celebration {
        draw_celebration(frame, app, area, opened.elapsed());
        return;
    }
    if let Some(opened) = app.opening {
        draw_opening(frame, app, area, opened.elapsed());
        return;
    }
    if let Some(viewer) = &app.viewer {
        draw_viewer(frame, app, viewer, area);
        return;
    }

    let guide = guide_lines(app, area.width.saturating_sub(4) as usize);
    let guide_height = guide
        .len()
        .clamp(1, usize::from(area.height.saturating_sub(4 + 8)).max(1));
    let [header, _, guide_area, _, panes, status] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(guide_height as u16),
        Constraint::Length(1),
        Constraint::Min(8),
        Constraint::Length(1),
    ])
    .areas(area);

    draw_header(frame, app, header);
    let guide_area = Rect {
        x: guide_area.x + 2,
        width: guide_area.width.saturating_sub(4),
        ..guide_area
    };
    frame.render_widget(Paragraph::new(Text::from(guide)), guide_area);

    match &app.source {
        Some(source) if panes.width >= SPLIT_WIDTH => {
            let longest = source
                .lines
                .iter()
                .map(|line| line.width())
                .max()
                .unwrap_or(0);
            let digits = source.lines.len().max(1).to_string().len();
            let wanted = (longest + digits + 3 + 2) as u16;
            let code_width = wanted.clamp(30, panes.width * 45 / 100);
            let [code, _, terminal] = Layout::horizontal([
                Constraint::Length(code_width),
                Constraint::Length(1),
                Constraint::Min(40),
            ])
            .areas(panes);
            draw_code_pane(frame, app, source, code);
            draw_terminal(frame, app, terminal);
        }
        _ => draw_terminal(frame, app, panes),
    }
    draw_status(frame, app, status);
}

fn progress_spans(app: &App, bar: bool) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    let mut previous: Option<Phase> = None;
    for (index, step) in app.steps.iter().enumerate().filter(|_| bar) {
        if previous.is_some_and(|phase| phase != step.phase) {
            spans.push(Span::raw(" "));
        }
        previous = Some(step.phase);
        let span = if index == app.step {
            Span::styled("▰", fg(ACCENT).add_modifier(Modifier::BOLD))
        } else if app.passed[index] {
            Span::styled("▰", fg(Color::Green))
        } else {
            Span::styled("▱", fg(DIM))
        };
        spans.push(span);
    }
    spans.push(Span::styled(
        format!("  {}/{} ", app.passed_count(), app.steps.len()),
        fg(DIM),
    ));
    spans
}

/// Cuts `text` to at most `width` columns, ending with `…` when shortened.
fn truncate(text: &str, width: usize) -> String {
    if text.width() <= width {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut used = 0;
    for ch in text.chars() {
        let ch_width = ch.width().unwrap_or(0);
        if used + ch_width + 1 > width {
            break;
        }
        out.push(ch);
        used += ch_width;
    }
    if width > 0 {
        out.push('…');
    }
    out
}

fn draw_header(frame: &mut Frame, app: &App, area: Rect) {
    let step = app.current();
    let badge = Span::styled(
        " SLITHER LAB ",
        Style::default()
            .fg(Color::Black)
            .bg(Color::Green)
            .add_modifier(Modifier::BOLD),
    );
    let phase = Span::styled(
        format!(
            "  {} {}/{}  ",
            step.phase.label(),
            app.step + 1,
            app.steps.len()
        ),
        fg(ACCENT),
    );
    let check = app.passed[app.step].then(|| Span::styled("  ✔", fg(Color::Green)));
    let fixed = badge.width() + phase.width() + check.as_ref().map_or(0, Span::width);
    let full = progress_spans(app, true);
    let fits = fixed + step.title.get().width() + 1 + usize::from(spans_width(&full))
        <= usize::from(area.width);
    let progress = if fits {
        full
    } else {
        progress_spans(app, false)
    };
    let room =
        usize::from(area.width).saturating_sub(fixed + 1 + usize::from(spans_width(&progress)));
    let [left, right] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length(spans_width(&progress)),
    ])
    .areas(area);
    let mut title = vec![
        badge,
        phase,
        Span::styled(truncate(step.title.get(), room), bold()),
    ];
    title.extend(check);
    frame.render_widget(Paragraph::new(Line::from(title)), left);
    frame.render_widget(Paragraph::new(Line::from(progress)), right);
}

fn goal(step: &Step) -> String {
    let detector = step.detector.as_deref().unwrap_or("detector");
    match step.expected {
        Expected::Version => t!(
            "Print the Slither version",
            "slither のバージョンを表示する"
        )
        .to_owned(),
        Expected::Detectors => t!("List the detectors", "detector の一覧を表示する").to_owned(),
        Expected::Finding => t!(
            format!("Get at least one {detector} result"),
            format!("{detector} の警告を 1 件以上出す")
        ),
        Expected::Clean => t!(
            format!("Confirm that {detector} finds nothing"),
            format!("{detector} の警告が 0 件になることを確かめる")
        ),
    }
}

/// A label in a fixed column with its text wrapped beside it.
fn labeled(label: &str, text: &str, style: Style, width: usize) -> Vec<Line<'static>> {
    labeled_segments(label, &[(text, style)], width)
}

fn labeled_segments(label: &str, segments: &[(&str, Style)], width: usize) -> Vec<Line<'static>> {
    let label_width: usize = t!(9, 8);
    output::wrap_prose(segments, width.saturating_sub(label_width))
        .into_iter()
        .enumerate()
        .map(|(index, row)| {
            let head = if index == 0 {
                format!(
                    "{label}{}",
                    " ".repeat(label_width.saturating_sub(label.width()))
                )
            } else {
                " ".repeat(label_width)
            };
            let mut spans = vec![Span::styled(head, fg(DIM))];
            spans.extend(row.spans);
            Line::from(spans)
        })
        .collect()
}

fn guide_lines(app: &App, width: usize) -> Vec<Line<'static>> {
    let step = app.current();
    let mut lines = Vec::new();
    for line in step.instruction.get().lines() {
        lines.extend(output::wrap_prose(&[(line, Style::default())], width));
    }
    let goal_style = if app.passed[app.step] {
        fg(Color::Green).add_modifier(Modifier::BOLD)
    } else {
        bold()
    };
    lines.extend(labeled(t!("Goal", "目標"), &goal(step), goal_style, width));
    let help = match (&step.detector, step.expected) {
        (Some(detector), _) => Some(format!("help {detector}")),
        (None, Expected::Detectors) => {
            Some(t!("help <check name>", "help <Check の名前>").to_owned())
        }
        _ => None,
    };
    if let Some(help) = help {
        lines.extend(labeled_segments(
            t!("Docs", "詳しく"),
            &[
                (&help, fg(ACCENT)),
                (
                    t!(
                        " shows the official documentation",
                        " で detector の公式の説明を読む"
                    ),
                    fg(DIM),
                ),
            ],
            width,
        ));
    }
    if let Some(sample) = &step.sample {
        lines.extend(labeled(
            t!("Try", "例"),
            &format!("$ {sample}"),
            fg(ACCENT),
            width,
        ));
    }
    if !step.explanation.get().is_empty() {
        lines.extend(labeled(
            t!("Reading", "読み方"),
            step.explanation.get(),
            Style::default(),
            width,
        ));
    }
    lines
}

/// Takes `take` columns of styled text after skipping `skip` columns.
fn slice_runs(runs: &[(String, Style)], skip: usize, take: usize) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    let mut column = 0;
    for (text, style) in runs {
        let mut piece = String::new();
        for ch in text.chars() {
            let cells = ch.width().unwrap_or(0);
            if column >= skip && column + cells <= skip + take {
                piece.push(ch);
            }
            column += cells;
        }
        if !piece.is_empty() {
            spans.push(Span::styled(piece, *style));
        }
        if column >= skip + take {
            break;
        }
    }
    spans
}

/// Numbered, coloured source lines around `source.selected`, with the lines
/// Slither pointed at marked in the gutter.
fn code_lines(
    source: &SourceView,
    marks: &Marks,
    height: usize,
    width: usize,
    cursor: bool,
) -> Vec<Line<'static>> {
    let total = source.lines.len();
    let first = source
        .selected
        .saturating_sub(height / 2)
        .min(total.saturating_sub(height));
    let digits = total.max(1).to_string().len();
    let code_width = width.saturating_sub(digits + 3);
    (first..total)
        .take(height)
        .map(|index| {
            let number = index + 1;
            let mark = marks.get(number);
            let here = cursor && index == source.selected;
            let (marker, marker_style) = match mark {
                _ if here => ("▶", fg(ACCENT)),
                Mark::Exact => ("●", fg(Color::Red)),
                Mark::Range => ("│", fg(Color::Red)),
                Mark::None => (" ", Style::default()),
            };
            let number_style = match mark {
                Mark::Exact => fg(Color::Red).add_modifier(Modifier::BOLD),
                _ if here => fg(ACCENT).add_modifier(Modifier::BOLD),
                _ => fg(DIM),
            };
            let mut spans = vec![
                Span::styled(marker, marker_style),
                Span::styled(format!("{number:>digits$}  "), number_style),
            ];
            spans.extend(slice_runs(&source.styled[index], source.column, code_width));
            let line = Line::from(spans);
            if here {
                line.patch_style(Modifier::BOLD)
            } else {
                line
            }
        })
        .collect()
}

fn draw_code_pane(frame: &mut Frame, app: &App, source: &SourceView, area: Rect) {
    app.code_area.set(Some(area));
    let marks = app.marks_for(source.file_name());
    let title = Line::from(vec![
        Span::raw(" "),
        Span::styled(source.file_name().to_owned(), bold()),
        Span::raw(" "),
    ]);
    let right = if marks.is_empty() {
        Line::styled(t!(" F2 full screen ", " F2 で全画面 "), fg(DIM))
    } else {
        Line::styled(flagged(&marks), fg(Color::Red))
    };
    let block = pane(title, DIM).title_top(right.right_aligned());
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let lines = code_lines(
        source,
        &marks,
        inner.height as usize,
        inner.width as usize,
        false,
    );
    frame.render_widget(Paragraph::new(lines), inner);
}

fn terminal_rows(app: &App, width: usize) -> (Vec<Line<'static>>, usize, Option<(usize, usize)>) {
    let dim = fg(DIM);
    let mut rows: Vec<Line<'static>> = Vec::new();
    let mut latest_command_row = 0;
    let entries = &app.entries[app.step];
    let all_clear = app.passed_count() == app.steps.len();
    for entry in entries {
        latest_command_row = rows.len();
        if !(entry.command.is_empty() && entry.status == Status::Error) {
            let mut prompt = vec![("$ ", dim), (entry.command.as_str(), bold())];
            if entry.status == Status::Interrupted {
                prompt.push(("^C", dim));
            }
            rows.extend(wrap(&prompt, width, None).0);
        }
        if !entry.output.is_empty() {
            if entry.status == Status::Error {
                for line in entry.output.lines() {
                    rows.extend(output::wrap_prose(&[(line, fg(Color::Red))], width));
                }
            } else if entry.status == Status::Doc {
                rows.extend(output::render_prose(&entry.output, width));
            } else {
                rows.extend(output::render(&entry.output, width));
            }
        }
        match entry.status {
            Status::Running => {
                let elapsed = app
                    .running_since()
                    .map(|start| start.elapsed())
                    .unwrap_or_default();
                let text = running_label(elapsed);
                rows.extend(
                    wrap(
                        &[
                            (&text, fg(Color::Yellow)),
                            (t!("  Ctrl+C stops it", "  Ctrl+C で中断"), dim),
                        ],
                        width,
                        None,
                    )
                    .0,
                );
            }
            Status::Exited(code) => {
                let code = code.map_or("?".to_owned(), |code| code.to_string());
                rows.extend(wrap_plain(
                    &t!(
                        format!("[exit code {code}]"),
                        format!("[終了コード {code}]")
                    ),
                    dim,
                    width,
                ));
            }
            Status::Cancelled => rows.extend(wrap_plain(
                t!("^C stopped", "^C 止めました"),
                fg(Color::Yellow),
                width,
            )),
            Status::TimedOut => rows.extend(wrap_plain(
                &t!(
                    format!("Stopped after {} seconds", TIMEOUT.as_secs()),
                    format!("{} 秒たっても終わらないため止めました", TIMEOUT.as_secs())
                ),
                fg(Color::Yellow),
                width,
            )),
            Status::Note | Status::Doc | Status::Error | Status::Interrupted => {}
        }
        match &entry.verdict {
            Some(Ok(())) => {
                let green = fg(Color::Green).add_modifier(Modifier::BOLD);
                let segments: &[(&str, Style)] = if all_clear {
                    &[
                        (
                            t!(
                                "✔ All clear! Well done",
                                "✔ 全課題クリア！おつかれさまでした"
                            ),
                            green,
                        ),
                        (
                            t!("  trophy opens the all-clear page", "  trophy で達成画面"),
                            dim,
                        ),
                    ]
                } else {
                    &[
                        (t!("✔ Cleared", "✔ クリア"), green),
                        (t!("  next moves on", "  next で次の課題へ"), dim),
                    ]
                };
                rows.extend(output::wrap_prose(segments, width));
            }
            Some(Err(reason)) => {
                rows.extend(output::wrap_prose(
                    &[("✘ ", fg(Color::Red)), (reason, fg(Color::Red))],
                    width,
                ));
            }
            None => {}
        }
    }
    let mut cursor = None;
    if app.running.is_none() {
        let input = app.editor.text();
        let prompt = fg(ACCENT).add_modifier(Modifier::BOLD);
        // The cursor index counts the two characters of "$ " before the input.
        let (prompt_rows, position) = wrap(
            &[("$ ", prompt), (&input, Style::default())],
            width,
            Some(app.editor.cursor() + 2),
        );
        cursor = position.map(|(row, column)| (rows.len() + row, column));
        rows.extend(prompt_rows);
    }
    (rows, latest_command_row, cursor)
}

fn draw_terminal(frame: &mut Frame, app: &App, area: Rect) {
    // Borders take one column on each side, and a column of padding on the left.
    let width = area.width.saturating_sub(3).max(1) as usize;
    let height = area.height.saturating_sub(2) as usize;
    let (rows, latest_command_row, cursor) = terminal_rows(app, width);

    let max_top = rows.len().saturating_sub(height);
    let top = match app.scroll {
        Scroll::Bottom => max_top,
        Scroll::LatestCommand => latest_command_row.min(max_top),
        Scroll::Row(row) => row.min(max_top),
    };
    app.view.set(TerminalView {
        top,
        max_top,
        height,
    });

    let workdir = app.workdir();
    let place = workdir
        .strip_prefix(&app.root)
        .ok()
        .filter(|relative| !relative.as_os_str().is_empty())
        .map(|relative| relative.display().to_string())
        .unwrap_or_else(|| {
            app.root
                .file_name()
                .map_or(".".to_owned(), |name| name.to_string_lossy().into_owned())
        });
    let border = if app.running.is_some() {
        Color::Yellow
    } else {
        match &app.feedback[app.step] {
            Some(Ok(())) => Color::Green,
            Some(Err(_)) => Color::Red,
            None => DIM,
        }
    };
    let mut right = Vec::new();
    if top < max_top {
        right.push(Span::styled(
            t!(
                format!(" ↓ {} more lines ", max_top - top),
                format!(" ↓ あと {} 行 ", max_top - top)
            ),
            fg(Color::Yellow),
        ));
    }
    if let Some(version) = &app.current().solc {
        right.push(Span::styled(format!(" solc {version} "), fg(DIM)));
    }
    let block = pane(
        Line::from(vec![
            Span::raw(" "),
            Span::styled(place, bold()),
            Span::raw(" "),
        ]),
        border,
    )
    .title_top(Line::from(right).right_aligned());
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let inner = Rect {
        x: inner.x + 1,
        width: inner.width.saturating_sub(1),
        ..inner
    };
    let visible: Vec<Line> = rows.into_iter().skip(top).take(height).collect();
    frame.render_widget(Paragraph::new(Text::from(visible)), inner);
    if let Some((row, column)) = cursor
        && (top..top + height).contains(&row)
    {
        frame.set_cursor_position((inner.x + column as u16, inner.y + (row - top) as u16));
    }
}

fn draw_status(frame: &mut Frame, app: &App, area: Rect) {
    let mut left = vec![Span::raw(" ")];
    if let Some(notice) = &app.notice {
        left.push(Span::styled(notice.clone(), fg(Color::Yellow)));
    } else if let Some(started) = app.running_since() {
        let elapsed = started.elapsed();
        left.push(Span::styled(running_label(elapsed), fg(Color::Yellow)));
    } else {
        match &app.feedback[app.step] {
            Some(Ok(())) | None if app.passed_count() == app.steps.len() => {
                left.push(Span::styled(
                    t!("✔ All clear", "✔ 全課題クリア"),
                    fg(Color::Green),
                ));
                left.push(Span::styled(
                    t!("  trophy opens the all-clear page", "  trophy で達成画面"),
                    fg(DIM),
                ));
            }
            Some(Ok(())) => {
                left.push(Span::styled(t!("✔ Cleared", "✔ クリア"), fg(Color::Green)));
                left.push(Span::styled(
                    t!("  next moves on", "  next で次へ"),
                    fg(DIM),
                ));
            }
            Some(Err(reason)) => {
                left.push(Span::styled(format!("✘ {reason}"), fg(Color::Red)));
            }
            None if app.passed[app.step] => {
                left.push(Span::styled(
                    t!("✔ Already cleared", "✔ クリア済み"),
                    fg(Color::Green),
                ));
            }
            None => left.push(Span::styled(
                t!("Type a command and press Enter", "コマンドを入力して Enter"),
                fg(DIM),
            )),
        }
    }
    let mut right = if app.running.is_some() {
        hints(&[("Ctrl+C", t!("stop", "中断"))])
    } else {
        hints(&[
            ("help", t!("commands", "使い方")),
            ("next/prev", t!("steps", "課題")),
            ("F2", t!("code", "コード")),
            ("Ctrl+D", t!("quit", "終了")),
        ])
    };
    right.push(Span::raw(" "));
    let right_width = spans_width(&right);
    if spans_width(&left) + right_width < area.width {
        let [left_area, right_area] =
            Layout::horizontal([Constraint::Min(0), Constraint::Length(right_width)]).areas(area);
        frame.render_widget(Paragraph::new(Line::from(left)), left_area);
        frame.render_widget(Paragraph::new(Line::from(right)), right_area);
    } else {
        frame.render_widget(Paragraph::new(Line::from(left)), area);
    }
}

fn draw_viewer(frame: &mut Frame, app: &App, viewer: &SourceView, area: Rect) {
    let [main, footer] = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(area);
    let marks = app.marks_for(viewer.file_name());
    let path = viewer
        .path
        .strip_prefix(&app.root)
        .unwrap_or(&viewer.path)
        .display()
        .to_string();
    let mut right = vec![Span::styled(
        format!(" {}/{} ", viewer.selected + 1, viewer.lines.len()),
        fg(DIM),
    )];
    if !marks.is_empty() {
        right.insert(0, Span::styled(flagged(&marks), fg(Color::Red)));
    }
    let block = pane(
        Line::from(vec![
            Span::raw(" "),
            Span::styled(path, bold()),
            Span::raw(" "),
        ]),
        ACCENT,
    )
    .title_top(Line::from(right).right_aligned());
    let inner = block.inner(main);
    frame.render_widget(block, main);
    let lines = code_lines(
        viewer,
        &marks,
        inner.height as usize,
        inner.width as usize,
        true,
    );
    frame.render_widget(Paragraph::new(lines), inner);

    let mut keys = vec![
        ("j/k", t!("line", "行")),
        ("Space/b", t!("page", "ページ")),
        ("g/G", t!("top/end", "先頭/末尾")),
        ("h/l", t!("sideways", "横")),
    ];
    if !marks.is_empty() {
        keys.push(("n/N", t!("flagged line", "警告の行")));
    }
    if let Some(other) = viewer.sibling() {
        let name = other
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        keys.push((
            "Tab",
            if name == "fixed.sol" {
                t!("fixed version", "修正版へ")
            } else {
                t!("vulnerable version", "脆弱版へ")
            },
        ));
    }
    keys.push(("q", t!("back", "戻る")));
    let mut spans = vec![Span::raw(" ")];
    spans.extend(hints(&keys));
    frame.render_widget(Paragraph::new(Line::from(spans)), footer);
}

/// "SLITHER" in a block font, one letter per entry.
const LOGO: [[&str; 6]; 7] = [
    [
        "███████╗",
        "██╔════╝",
        "███████╗",
        "╚════██║",
        "███████║",
        "╚══════╝",
    ],
    [
        "██╗     ",
        "██║     ",
        "██║     ",
        "██║     ",
        "███████╗",
        "╚══════╝",
    ],
    ["██╗", "██║", "██║", "██║", "██║", "╚═╝"],
    [
        "████████╗",
        "╚══██╔══╝",
        "   ██║   ",
        "   ██║   ",
        "   ██║   ",
        "   ╚═╝   ",
    ],
    [
        "██╗  ██╗",
        "██║  ██║",
        "███████║",
        "██╔══██║",
        "██║  ██║",
        "╚═╝  ╚═╝",
    ],
    [
        "███████╗",
        "██╔════╝",
        "█████╗  ",
        "██╔══╝  ",
        "███████╗",
        "╚══════╝",
    ],
    [
        "██████╗ ",
        "██╔══██╗",
        "██████╔╝",
        "██╔══██╗",
        "██║  ██║",
        "╚═╝  ╚═╝",
    ],
];

/// "SECURITY LAB" in a light three-row font, set under "SLITHER" so the
/// opening names this lab rather than Slither itself.
const SUBTITLE: [[&str; 3]; 12] = [
    ["┏━┓", "┗━┓", "┗━┛"],
    ["┏━╸", "┣╸ ", "┗━╸"],
    ["┏━╸", "┃  ", "┗━╸"],
    ["╻ ╻", "┃ ┃", "┗━┛"],
    ["┏━┓", "┣┳┛", "╹┗╸"],
    ["╻", "┃", "╹"],
    ["╺┳╸", " ┃ ", " ╹ "],
    ["╻ ╻", "┗┳┛", " ╹ "],
    ["", "", ""],
    ["╻  ", "┃  ", "┗━╸"],
    ["┏━┓", "┣━┫", "╹ ╹"],
    ["┏┓ ", "┣┻┓", "┗━┛"],
];

/// A green-to-blue ramp from the 256-colour palette, which nearly every
/// terminal supports.
const RAMP: [u8; 8] = [41, 42, 43, 44, 38, 39, 33, 27];

fn ramp(column: usize, width: usize) -> Color {
    Color::Indexed(RAMP[(column * RAMP.len() / width.max(1)).min(RAMP.len() - 1)])
}

/// How far one part of the opening animation has got, from 0 to 1. The part
/// runs from `start` to `end`, as fractions of the whole animation.
fn stage(elapsed: Duration, start: f32, end: f32) -> f32 {
    let whole = elapsed.as_secs_f32() / OPENING_ANIMATION.as_secs_f32();
    ((whole - start) / (end - start)).clamp(0.0, 1.0)
}

/// Joins the letters of a block font into rows, with `gap` spaces between letters.
fn letter_rows<const ROWS: usize>(letters: &[[&str; ROWS]], gap: usize) -> Vec<String> {
    (0..ROWS)
        .map(|row| {
            letters
                .iter()
                .map(|letter| letter[row])
                .collect::<Vec<_>>()
                .join(&" ".repeat(gap))
        })
        .collect()
}

/// Reveals `rows` left to right as `progress` goes from 0 to 1, with a bright
/// head like a passing light. Characters for which `solid` holds take the
/// colour ramp; the rest, such as the block font's shadow, stay dim.
fn sweep(rows: &[String], progress: f32, solid: impl Fn(char) -> bool) -> Vec<Line<'static>> {
    let width = rows
        .iter()
        .map(|row| row.chars().count())
        .max()
        .unwrap_or(0);
    let head = (progress * (width + 8) as f32) as usize;
    rows.iter()
        .map(|row| {
            let spans: Vec<Span> = row
                .chars()
                .enumerate()
                .map(|(column, ch)| {
                    let style = if column >= head {
                        return Span::raw(" ");
                    } else if column + 3 >= head && progress < 1.0 {
                        fg(Color::White).add_modifier(Modifier::BOLD)
                    } else if solid(ch) {
                        fg(ramp(column, width))
                    } else {
                        fg(DIM)
                    };
                    Span::styled(ch.to_string(), style)
                })
                .collect();
            Line::from(spans)
        })
        .collect()
}

const A: [&str; 6] = [
    " █████╗ ",
    "██╔══██╗",
    "███████║",
    "██╔══██║",
    "██║  ██║",
    "╚═╝  ╚═╝",
];
const C: [&str; 6] = [
    " ██████╗",
    "██╔════╝",
    "██║     ",
    "██║     ",
    "╚██████╗",
    " ╚═════╝",
];
const GAP: [&str; 6] = ["  "; 6];

/// "ALL CLEAR" in the same block font as the opening's "SLITHER".
const ALL_CLEAR: [[&str; 6]; 9] = [A, LOGO[1], LOGO[1], GAP, C, LOGO[1], LOGO[5], A, LOGO[6]];

/// Spreads `index` into a pseudo-random number, the same every frame.
fn scramble(index: u64) -> u64 {
    let mut x = index.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^ (x >> 29)
}

/// Confetti falling through the blank cells of `area`, outside `keep_clear`.
fn confetti(frame: &mut Frame, area: Rect, keep_clear: Rect, elapsed: Duration) {
    const PIECES: [char; 4] = ['*', '+', '.', '\''];
    const COLORS: [Color; 6] = [
        Color::Yellow,
        Color::Magenta,
        Color::Cyan,
        Color::Green,
        Color::LightRed,
        Color::LightBlue,
    ];
    let seconds = elapsed.as_secs_f32();
    let height = f32::from(area.height) + 6.0;
    let count = usize::from(area.width) * usize::from(area.height) / 40;
    let buffer = frame.buffer_mut();
    for index in 0..count as u64 {
        let speed = 2.0 + (scramble(index + 7_919) % 50) as f32 / 10.0;
        let start = (scramble(index + 104_729) % 1_000) as f32 / 1_000.0 * height;
        let fall = (start + seconds * speed) % height;
        if fall >= f32::from(area.height) {
            continue;
        }
        let sway = ((seconds * 1.3 + index as f32).sin() * 1.5).round() as i32;
        let column = (scramble(index) % u64::from(area.width)) as i32 + sway;
        let Ok(column) = u16::try_from(column.clamp(0, i32::from(area.width) - 1)) else {
            continue;
        };
        let position = Position::new(area.x + column, area.y + fall as u16);
        if keep_clear.contains(position) {
            continue;
        }
        if let Some(cell) = buffer.cell_mut(position)
            && cell.symbol() == " "
        {
            cell.set_char(PIECES[index as usize % PIECES.len()])
                .set_fg(COLORS[scramble(index + 31) as usize % COLORS.len()]);
        }
    }
}

/// " ● 3 flagged " for the lines a warning points at.
fn flagged(marks: &Marks) -> String {
    let count = marks.points().len();
    t!(format!(" ● {count} flagged "), format!(" ● {count} 箇所 "))
}

/// "⠋ running 1.2s" while a command runs.
fn running_label(elapsed: Duration) -> String {
    let seconds = elapsed.as_secs_f32();
    t!(
        format!("{} running {seconds:.1}s", spinner(elapsed)),
        format!("{} 実行中 {seconds:.1}s", spinner(elapsed))
    )
}

fn section(title: &str) -> Line<'static> {
    Line::styled(title.to_owned(), fg(ACCENT).add_modifier(Modifier::BOLD))
}

/// The page shown when every step is clear: a record of what was learned,
/// where to go next, and an invitation to help grow the lab.
fn draw_celebration(frame: &mut Frame, app: &App, area: Rect, elapsed: Duration) {
    let banner = letter_rows(&ALL_CLEAR, 0);
    let big = usize::from(area.width) >= banner[0].chars().count() + 4 && area.height >= 30;
    let reveal = stage(elapsed, 0.0, 0.7);
    let mut head = if big {
        sweep(&banner, reveal, |ch| ch == '█')
    } else {
        let spans = sweep(&["★ ALL CLEAR ★".to_owned()], reveal, |_| true)
            .into_iter()
            .flat_map(|line| line.spans)
            .map(|span| span.patch_style(Modifier::BOLD))
            .collect::<Vec<_>>();
        vec![Line::from(spans)]
    };
    let mut detectors: Vec<&str> = Vec::new();
    for detector in app.steps.iter().filter_map(|step| step.detector.as_deref()) {
        if !detectors.contains(&detector) {
            detectors.push(detector);
        }
    }
    head.push(Line::default());
    head.push(Line::styled(
        t!(
            "You cleared every step of SLITHER SECURITY LAB!",
            "SLITHER SECURITY LAB の全課題をクリアしました！"
        ),
        bold(),
    ));
    let (steps, count, runs) = (app.steps.len(), detectors.len(), app.commands_run());
    head.push(Line::styled(
        t!(
            format!("{steps} steps   {count} detectors   {runs} commands run this session"),
            format!("{steps} 手順   {count} detectors   このセッションで {runs} 回実行")
        ),
        fg(DIM),
    ));

    let column_width = area.width.saturating_sub(4).min(72);
    let inner_width = usize::from(column_width).saturating_sub(2);
    let mut body = vec![section(t!("Detectors you used", "身につけた detector"))];
    let known = match &app.docs {
        Some(Ok(known)) => known.as_slice(),
        _ => &[],
    };
    // Names are packed into rows whole, never split across them.
    let mut row: Vec<Span> = vec![Span::raw("  ")];
    let mut used = 2;
    for detector in &detectors {
        let style = crate::docs::find(known, detector)
            .ok()
            .and_then(|found| output::severity_style(&found.impact))
            .unwrap_or_default();
        if used > 2 && used + 2 + detector.width() > usize::from(column_width) {
            body.push(Line::from(std::mem::replace(
                &mut row,
                vec![Span::raw("  ")],
            )));
            used = 2;
        }
        if used > 2 {
            row.push(Span::raw("  "));
            used += 2;
        }
        row.push(Span::styled((*detector).to_owned(), style));
        used += detector.width();
    }
    body.push(Line::from(row));
    body.push(Line::default());
    body.push(section(t!("Next steps", "次の一歩")));
    let read_all = match known.len() {
        0 => t!(
            "read about every detector",
            "すべての detector の説明を読む"
        )
        .to_owned(),
        total => t!(
            format!("read about all {total} detectors"),
            format!("{total} 個の detector の説明を読む")
        ),
    };
    let next_steps = [
        (
            "$ slither .",
            t!("analyze your own project", "自分のプロジェクトを解析する").to_owned(),
        ),
        (
            "$ slither . --print human-summary",
            t!(
                "get an overview of the contracts",
                "コントラクトの概要を見る"
            )
            .to_owned(),
        ),
        ("$ help <detector>", read_all),
    ];
    let command_width = next_steps
        .iter()
        .map(|(command, _)| command.len())
        .max()
        .unwrap_or(0);
    for (command, what) in &next_steps {
        let command = format!("{command:command_width$}");
        let segments = [
            ("  ", Style::default()),
            (command.as_str(), fg(ACCENT)),
            ("  ", Style::default()),
            (what.as_str(), fg(DIM)),
        ];
        body.extend(wrap(&segments, usize::from(column_width), None).0);
    }
    body.push(Line::default());
    body.push(section(t!(
        "Help this lab grow",
        "この Lab を一緒に育てませんか？"
    )));
    for text in [
        t!(
            "New lessons, better explanations and bug reports are all welcome.",
            "新しい課題、説明の改善、不具合の報告を歓迎しています。"
        ),
        t!(
            "CONTRIBUTING.md explains how to add a lesson.",
            "課題の足し方は CONTRIBUTING.ja.md にまとめてあります。"
        ),
    ] {
        for row in output::wrap_prose(&[(text, Style::default())], inner_width) {
            let mut spans = vec![Span::raw("  ")];
            spans.extend(row.spans);
            body.push(Line::from(spans));
        }
    }
    let repository = env!("CARGO_PKG_REPOSITORY");
    if !repository.is_empty() {
        body.push(Line::from(vec![
            Span::raw("  "),
            Span::styled(repository, fg(ACCENT).add_modifier(Modifier::UNDERLINED)),
        ]));
    }

    let footer = Line::from(hints(&[(
        "Enter",
        t!("back to the terminal", "ターミナルに戻る"),
    )]));
    let height = head.len() + 1 + body.len() + 1 + 1;
    let top = area.y + area.height.saturating_sub(height as u16) / 2;
    let head_area = Rect::new(area.x, top, area.width, head.len() as u16);
    let body_area = Rect::new(
        area.x + (area.width - column_width) / 2,
        head_area.bottom() + 1,
        column_width,
        body.len() as u16,
    )
    .intersection(area);
    let footer_area = Rect::new(area.x, body_area.bottom() + 1, area.width, 1).intersection(area);
    // Confetti stays out of the text: everything between the widest lines.
    let widest = if big {
        banner[0].chars().count() as u16
    } else {
        0
    };
    let left = body_area
        .x
        .min(area.x + area.width.saturating_sub(widest) / 2);
    let left = left.saturating_sub(3).max(area.x);
    let content = Rect::new(
        left,
        head_area.y.saturating_sub(1).max(area.y),
        area.width.saturating_sub((left - area.x) * 2),
        footer_area.bottom().saturating_sub(head_area.y) + 2,
    )
    .intersection(area);

    frame.render_widget(
        Paragraph::new(Text::from(head)).alignment(Alignment::Center),
        head_area.intersection(area),
    );
    frame.render_widget(Paragraph::new(Text::from(body)), body_area);
    frame.render_widget(
        Paragraph::new(footer).alignment(Alignment::Center),
        footer_area,
    );
    confetti(frame, area, content, elapsed);
}

/// The oldest Slither whose detector names match the lessons.
const MIN_SLITHER: &str = "0.11";

/// Whether `version`, such as "0.11.6", is at least [`MIN_SLITHER`].
/// A version that cannot be read is given the benefit of the doubt.
fn supported_slither(version: &str) -> bool {
    let parse = |text: &str| -> Option<Vec<u32>> {
        text.split('.')
            .map(|part| part.trim().parse().ok())
            .collect()
    };
    match (parse(version), parse(MIN_SLITHER)) {
        (Some(have), Some(need)) => have >= need,
        _ => true,
    }
}

fn phase_progress(app: &App, phase: Phase) -> Vec<Span<'static>> {
    let mut spans = vec![Span::styled(format!("{} ", phase.label()), fg(DIM))];
    for (index, step) in app.steps.iter().enumerate() {
        if step.phase == phase {
            spans.push(if app.passed[index] {
                Span::styled("▰", fg(Color::Green))
            } else {
                Span::styled("▱", fg(DIM))
            });
        }
    }
    spans
}

fn draw_opening(frame: &mut Frame, app: &App, area: Rect, elapsed: Duration) {
    let title = letter_rows(&LOGO, 0);
    let subtitle = letter_rows(&SUBTITLE, 1);
    let logo_width = title[0].chars().count();
    let big = usize::from(area.width) >= logo_width + 4 && area.height >= 22;
    // "SLITHER" sweeps in first, then "SECURITY LAB" follows before it ends.
    let first = stage(elapsed, 0.0, 0.6);
    let second = stage(elapsed, 0.45, 1.0);
    let mut lines = Vec::new();
    if big {
        lines.extend(sweep(&title, first, |ch| ch == '█'));
        lines.push(Line::default());
        lines.extend(sweep(&subtitle, second, |ch| ch != ' '));
    } else {
        let bold_sweep = |text: &str, progress| {
            sweep(&[text.to_owned()], progress, |_| true)
                .into_iter()
                .flat_map(|line| line.spans)
                .map(|span| span.patch_style(Modifier::BOLD))
                .collect::<Vec<_>>()
        };
        let mut spans = bold_sweep("SLITHER", first);
        spans.push(Span::raw(" "));
        spans.extend(bold_sweep("SECURITY LAB", second));
        lines.push(Line::from(spans));
    }
    lines.push(Line::default());
    lines.push(Line::raw(t!(
        "Run Slither's detectors yourself and see what they catch.",
        "Slither の detector を自分の手で動かして確かめる。"
    )));
    lines.push(Line::default());

    let mut progress = phase_progress(app, Phase::Tutorial);
    progress.push(Span::raw("    "));
    progress.extend(phase_progress(app, Phase::Challenge));
    progress.push(Span::styled(
        t!(
            format!("    {}/{} cleared", app.passed_count(), app.steps.len()),
            format!("    {}/{} クリア", app.passed_count(), app.steps.len())
        ),
        fg(DIM),
    ));
    lines.push(Line::from(progress));
    lines.push(Line::default());

    lines.push(match &app.slither_version {
        None => Line::styled(t!("Checking slither…", "slither を確認しています…"), fg(DIM)),
        Some(Ok(version)) if !supported_slither(version) => Line::styled(
            t!(
                format!("! slither {version} is too old. Update to {MIN_SLITHER} or later (see Setup in the README)"),
                format!("! slither {version} は古い版です。{MIN_SLITHER} 以降に更新してください（README.ja.md の「準備」）")
            ),
            fg(Color::Yellow),
        ),
        Some(Ok(version)) => Line::from(vec![
            Span::styled("✔ ", fg(Color::Green)),
            Span::styled(format!("slither {version}"), fg(DIM)),
        ]),
        Some(Err(error)) => Line::styled(format!("✘ {error}"), fg(Color::Red)),
    });
    lines.push(Line::default());

    let action = if app.passed_count() == 0 {
        t!("start", "はじめる")
    } else if app.passed_count() == app.steps.len() {
        t!("look back", "ふりかえる")
    } else {
        t!("continue", "続きから")
    };
    lines.push(Line::from(vec![
        Span::styled("❯ ", fg(ACCENT).add_modifier(Modifier::BOLD)),
        Span::styled("Enter", bold()),
        Span::raw(format!("  {action}  ")),
        Span::styled(
            format!("{}. {}", app.step + 1, app.current().title.get()),
            fg(DIM),
        ),
    ]));
    lines.push(Line::default());
    lines.push(Line::from(hints(&[("q", t!("quit", "終了"))])));

    let height = (lines.len() as u16).min(area.height);
    let top = area.y + (area.height - height) / 2;
    frame.render_widget(
        Paragraph::new(Text::from(lines)).alignment(Alignment::Center),
        Rect::new(area.x, top, area.width, height),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_slither_versions_are_flagged() {
        assert!(supported_slither("0.11.6"));
        assert!(supported_slither("0.12.0"));
        assert!(supported_slither("1.0"));
        assert!(!supported_slither("0.8.3"));
        assert!(!supported_slither("0.10.4"));
        assert!(supported_slither("dev"));
    }

    #[test]
    fn logo_letters_have_even_rows() {
        for letter in LOGO {
            let width = letter[0].chars().count();
            assert!(letter.iter().all(|row| row.chars().count() == width));
        }
        for letter in SUBTITLE {
            let width = letter[0].chars().count();
            assert!(letter.iter().all(|row| row.chars().count() == width));
        }
    }

    #[test]
    fn the_subtitle_follows_the_title_and_both_finish() {
        let at = |fraction: f32| OPENING_ANIMATION.mul_f32(fraction);
        assert_eq!(stage(at(0.3), 0.45, 1.0), 0.0);
        assert!(stage(at(0.3), 0.0, 0.6) > 0.0);
        assert_eq!(stage(at(1.0), 0.0, 0.6), 1.0);
        assert_eq!(stage(at(1.0), 0.45, 1.0), 1.0);
        let rows = letter_rows(&SUBTITLE, 1);
        let shown: String = sweep(&rows, 1.0, |ch| ch != ' ')[0].to_string();
        assert_eq!(shown, rows[0]);
    }

    #[test]
    fn slicing_code_respects_wide_characters() {
        let runs = vec![("aあb".to_owned(), Style::default())];
        let text = |spans: Vec<Span>| {
            spans
                .iter()
                .map(|span| span.content.to_string())
                .collect::<String>()
        };
        assert_eq!(text(slice_runs(&runs, 0, 3)), "aあ");
        assert_eq!(text(slice_runs(&runs, 1, 2)), "あ");
        assert_eq!(text(slice_runs(&runs, 0, 2)), "a");
    }
}
