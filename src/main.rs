#[macro_use]
mod i18n;
mod check;
mod code;
mod diff;
mod docs;
mod grade;
mod model;
mod output;
mod progress;
mod scan;
mod shell;
mod ui;

use crossterm::event::{
    self, DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseEvent, MouseEventKind,
};
use model::{Chapter, Expected, Step};
use progress::Progress;
use ratatui::layout::{Position, Rect};
use scan::{Finish, Job, Message, RunResult};
use shell::LineEditor;
use std::cell::Cell;
use std::error::Error;
use std::io::IsTerminal;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};
use unicode_width::UnicodeWidthStr;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Running,
    Exited(Option<i32>),
    Cancelled,
    TimedOut,
    /// Output of a built-in command such as `ls`.
    Note,
    /// Prose and word lists, such as detector documentation or Tab
    /// candidates: wrapped at spaces rather than mid-word.
    Doc,
    /// A built-in command or a launch that failed.
    Error,
    /// Ctrl+C at the prompt: the line was abandoned.
    Interrupted,
}

impl From<Finish> for Status {
    fn from(finish: Finish) -> Self {
        match finish {
            Finish::Exited(code) => Self::Exited(code),
            Finish::Cancelled => Self::Cancelled,
            Finish::TimedOut => Self::TimedOut,
        }
    }
}

/// One prompt in the scrollback: what was typed and what came back.
pub struct Entry {
    pub command: String,
    pub output: String,
    pub status: Status,
    pub verdict: Option<Result<(), String>>,
}

#[derive(Clone)]
pub struct SourceView {
    pub path: PathBuf,
    pub lines: Vec<String>,
    pub styled: Vec<code::Styled>,
    pub selected: usize,
    pub column: usize,
    /// When the file was last changed, to notice edits made elsewhere.
    modified: Option<std::time::SystemTime>,
    /// The file Tab switches to, when it is not a vulnerable/fixed pair.
    pub other: Option<PathBuf>,
}

impl SourceView {
    fn open(path: PathBuf) -> Self {
        let lines: Vec<String> = match std::fs::read_to_string(&path) {
            Ok(content) => content
                .lines()
                .map(|line| output::reveal_hidden(&line.replace('\t', "    ")))
                .collect(),
            Err(error) => vec![t!(
                format!("Cannot read: {error}"),
                format!("読めません: {error}")
            )],
        };
        let styled = if path.extension().is_some_and(|extension| extension == "sol") {
            code::highlight(&lines)
        } else {
            lines
                .iter()
                .map(|line| vec![(line.clone(), Default::default())])
                .collect()
        };
        let modified = std::fs::metadata(&path)
            .and_then(|metadata| metadata.modified())
            .ok();
        Self {
            path,
            lines,
            styled,
            selected: 0,
            column: 0,
            modified,
            other: None,
        }
    }

    /// Reads the file again if it changed since it was opened, keeping the
    /// place. Returns whether it did.
    fn refresh(&mut self) -> bool {
        let modified = std::fs::metadata(&self.path)
            .and_then(|metadata| metadata.modified())
            .ok();
        if modified == self.modified {
            return false;
        }
        let mut fresh = Self::open(self.path.clone());
        fresh.selected = self.selected.min(fresh.lines.len().saturating_sub(1));
        fresh.column = self.column;
        fresh.other = self.other.take();
        *self = fresh;
        true
    }

    pub fn file_name(&self) -> &str {
        self.path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("")
    }

    /// The other half of a vulnerable.sol / fixed.sol pair, or the file
    /// this one was opened to compare with.
    pub fn sibling(&self) -> Option<PathBuf> {
        if let Some(other) = &self.other {
            return Some(other.clone()).filter(|path| path.is_file());
        }
        let other = match self.file_name() {
            "vulnerable.sol" => "fixed.sol",
            "fixed.sol" => "vulnerable.sol",
            _ => return None,
        };
        Some(self.path.with_file_name(other)).filter(|path| path.is_file())
    }

    fn move_line(&mut self, delta: isize) {
        let last = self.lines.len().saturating_sub(1);
        self.selected = self.selected.saturating_add_signed(delta).min(last);
    }

    /// Moves to the next (or previous) line Slither pointed at.
    fn jump_to_mark(&mut self, marks: &code::Marks, forward: bool) {
        let current = self.selected + 1;
        let points = marks.points();
        let target = if forward {
            points
                .iter()
                .find(|line| **line > current)
                .or(points.first())
        } else {
            points
                .iter()
                .rev()
                .find(|line| **line < current)
                .or(points.last())
        };
        if let Some(line) = target {
            self.selected = line - 1;
        }
    }
}

/// Where the terminal pane is scrolled to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scroll {
    /// Follow the newest line, like a shell.
    Bottom,
    /// Show the latest command at the top, for long tables read from the start.
    LatestCommand,
    /// A fixed first visible row, after PageUp/PageDown or the wheel.
    Row(usize),
}

/// What the terminal pane last rendered, so paging can start from it.
#[derive(Clone, Copy, Default)]
pub struct TerminalView {
    pub top: usize,
    pub max_top: usize,
    pub height: usize,
}

struct Running {
    job: Job,
    step: usize,
    started: Instant,
}

/// Which completion page is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    AllClear,
    Chapter(Chapter),
}

pub struct App {
    root: PathBuf,
    steps: Vec<Step>,
    step: usize,
    editor: LineEditor,
    history: Vec<String>,
    history_index: Option<usize>,
    draft: String,
    entries: Vec<Vec<Entry>>,
    passed: Vec<bool>,
    progress: Progress,
    feedback: Vec<Option<Result<(), String>>>,
    /// When the opening screen was shown, while it is still up.
    opening: Option<Instant>,
    /// The completion page and when it was opened, while it is up.
    celebration: Option<(Page, Instant)>,
    source: Option<SourceView>,
    /// The full-screen code reader, while it is open.
    viewer: Option<SourceView>,
    scroll: Scroll,
    view: Cell<TerminalView>,
    /// Where the code pane was drawn, for the mouse wheel.
    code_area: Cell<Option<Rect>>,
    running: Option<Running>,
    tx: Sender<Message>,
    rx: Receiver<Message>,
    /// `slither --version`, checked at start-up for the opening screen.
    slither_version: Option<Result<String, String>>,
    version_rx: Option<Receiver<Result<String, String>>>,
    /// The detector documentation shipped with Slither, loaded at start-up.
    docs: Option<Result<Vec<docs::Detector>, String>>,
    docs_rx: Option<Receiver<Result<Vec<docs::Detector>, String>>>,
    /// `help DETECTOR` entries asked for before the documentation arrived:
    /// (step, entry index, detector name).
    pending_docs: Vec<(usize, usize, String)>,
    /// A one-off hint in the status bar, cleared by the next key.
    notice: Option<String>,
    /// A file to open in the learner's editor once the screen is handed over.
    pending_edit: Option<PathBuf>,
    quit: bool,
}

impl App {
    fn new(root: PathBuf, steps: Vec<Step>, progress: Progress) -> Self {
        let (tx, rx) = mpsc::channel();
        let entries = (0..steps.len()).map(|_| Vec::new()).collect();
        let passed: Vec<bool> = steps
            .iter()
            .map(|step| progress.completed.contains(&step.id))
            .collect();
        let step = passed
            .iter()
            .position(|passed| !passed)
            .unwrap_or(steps.len() - 1);
        let feedback = vec![None; steps.len()];
        let mut app = Self {
            root,
            steps,
            step,
            editor: LineEditor::default(),
            history: Vec::new(),
            history_index: None,
            draft: String::new(),
            entries,
            passed,
            progress,
            feedback,
            opening: None,
            celebration: None,
            source: None,
            viewer: None,
            scroll: Scroll::Bottom,
            view: Cell::new(TerminalView::default()),
            code_area: Cell::new(None),
            running: None,
            tx,
            rx,
            slither_version: None,
            version_rx: None,
            docs: None,
            docs_rx: None,
            pending_docs: Vec::new(),
            notice: None,
            pending_edit: None,
            quit: false,
        };
        app.load_source();
        app
    }

    fn current(&self) -> &Step {
        &self.steps[self.step]
    }

    fn passed_count(&self) -> usize {
        self.passed.iter().filter(|passed| **passed).count()
    }

    fn workdir(&self) -> PathBuf {
        self.current().workdir(&self.root)
    }

    fn all_clear(&self) -> bool {
        self.passed_count() == self.steps.len()
    }

    /// The chapters in the catalog, in order.
    fn chapters(&self) -> Vec<Chapter> {
        Chapter::ALL
            .into_iter()
            .filter(|chapter| self.steps.iter().any(|step| step.chapter == *chapter))
            .collect()
    }

    /// The steps of `chapter`, which sit next to each other in the catalog.
    fn chapter_steps(&self, chapter: Chapter) -> std::ops::Range<usize> {
        let start = self
            .steps
            .iter()
            .position(|step| step.chapter == chapter)
            .unwrap_or(0);
        let end = self
            .steps
            .iter()
            .rposition(|step| step.chapter == chapter)
            .map_or(start, |last| last + 1);
        start..end
    }

    /// Cleared and total steps in `chapter`.
    fn chapter_progress(&self, chapter: Chapter) -> (usize, usize) {
        let range = self.chapter_steps(chapter);
        let total = range.len();
        (range.filter(|index| self.passed[*index]).count(), total)
    }

    fn chapter_clear(&self, chapter: Chapter) -> bool {
        let (passed, total) = self.chapter_progress(chapter);
        total > 0 && passed == total
    }

    /// The detectors taught in `chapter`, in catalog order.
    fn chapter_detectors(&self, chapter: Chapter) -> Vec<&str> {
        let mut detectors: Vec<&str> = Vec::new();
        for step in &self.steps[self.chapter_steps(chapter)] {
            let names = step.detector.iter().chain(&step.answer);
            for detector in names.map(String::as_str) {
                if !detectors.contains(&detector) {
                    detectors.push(detector);
                }
            }
        }
        detectors
    }

    /// How many commands were run in this session, for the completion page.
    pub fn commands_run(&self) -> usize {
        self.entries
            .iter()
            .flatten()
            .filter(|entry| matches!(entry.status, Status::Exited(_)))
            .count()
    }

    /// Every detector name Slither knows, or the lessons' ones until loaded.
    fn detectors(&self) -> Vec<String> {
        match &self.docs {
            Some(Ok(detectors)) => detectors
                .iter()
                .map(|detector| detector.check.clone())
                .collect(),
            _ => self
                .steps
                .iter()
                .filter_map(|step| step.detector.clone())
                .collect(),
        }
    }

    fn load_source(&mut self) {
        if let Err(error) = self.prepare_work_copy() {
            self.notice = Some(error);
        }
        self.source = self.current().file(&self.root).map(SourceView::open);
    }

    /// The original of the file a `fix` step works on.
    fn original(&self) -> Option<PathBuf> {
        let target = self.current().target.as_deref()?;
        Some(self.root.join(target))
    }

    /// Copies the target of a `fix` step into the working directory the first
    /// time the step is opened, so the lesson files stay as they are.
    fn prepare_work_copy(&self) -> Result<(), String> {
        let step = self.current();
        if step.expected != Expected::Fix {
            return Ok(());
        }
        let (Some(original), Some(copy)) = (self.original(), step.file(&self.root)) else {
            return Ok(());
        };
        if copy.exists() {
            return Ok(());
        }
        let copied = copy
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::copy(&original, &copy));
        copied.map(|_| ()).map_err(|error| {
            t!(
                format!("Cannot make a working copy: {error}"),
                format!("作業用のコピーを作れません: {error}")
            )
        })
    }

    /// Asks Slither for its version and its detector documentation, in the background.
    fn load_from_slither(&mut self) {
        let (tx, rx) = mpsc::channel();
        self.docs_rx = Some(rx);
        std::thread::spawn(move || {
            let _ = tx.send(docs::load());
        });
        let (tx, rx) = mpsc::channel();
        self.version_rx = Some(rx);
        std::thread::spawn(move || {
            let result = std::process::Command::new("slither")
                .arg("--version")
                .stdin(std::process::Stdio::null())
                .output()
                .map_err(|_| {
                    t!(
                        "slither was not found. See Setup in the README.",
                        "slither が見つかりません。README.ja.md の「準備」を確認してください。"
                    )
                    .to_owned()
                })
                .and_then(|output| {
                    let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
                    if output.status.success() && !text.is_empty() {
                        Ok(text)
                    } else {
                        Err(t!(
                            "slither --version failed.",
                            "slither --version が失敗しました。"
                        )
                        .to_owned())
                    }
                });
            let _ = tx.send(result);
        });
    }

    /// The lines of `filename` that the latest Slither run in this step points at.
    pub fn marks_for(&self, filename: &str) -> code::Marks {
        self.entries[self.step]
            .iter()
            .rev()
            .find(|entry| matches!(entry.status, Status::Exited(_)) && is_slither(&entry.command))
            .map(|entry| code::Marks::parse(&scan::strip_ansi(&entry.output), filename))
            .unwrap_or_default()
    }

    fn go_to_step(&mut self, index: usize) {
        self.step = index.min(self.steps.len() - 1);
        self.editor.clear();
        self.history_index = None;
        self.scroll = Scroll::Bottom;
        self.load_source();
    }

    fn push(&mut self, command: &str, output: impl Into<String>, status: Status) {
        self.entries[self.step].push(Entry {
            command: command.to_owned(),
            output: output.into(),
            status,
            verdict: None,
        });
    }

    fn clear_screen(&mut self) {
        if self.running.is_none() {
            self.entries[self.step].clear();
            self.scroll = Scroll::Bottom;
        }
    }

    fn scroll_by(&mut self, delta: isize) {
        let view = self.view.get();
        let top = view.top.saturating_add_signed(delta).min(view.max_top);
        self.scroll = if top >= view.max_top {
            Scroll::Bottom
        } else {
            Scroll::Row(top)
        };
    }

    fn page(&mut self, down: bool) {
        let page = self.view.get().height.saturating_sub(1).max(1) as isize;
        self.scroll_by(if down { page } else { -page });
    }

    fn recall(&mut self, older: bool) {
        if self.history.is_empty() {
            return;
        }
        let last = self.history.len() - 1;
        let next = match (self.history_index, older) {
            (None, true) => {
                self.draft = self.editor.text();
                Some(last)
            }
            (Some(index), true) => Some(index.saturating_sub(1)),
            (Some(index), false) if index < last => Some(index + 1),
            (_, false) => None,
        };
        if next.is_none() && self.history_index.is_none() {
            return;
        }
        self.history_index = next;
        match next {
            Some(index) => {
                let command = self.history[index].clone();
                self.editor.set(&command);
            }
            None => {
                let draft = std::mem::take(&mut self.draft);
                self.editor.set(&draft);
            }
        }
    }

    /// The steps of one chapter, numbered within it.
    fn steps_listing(&self, chapter: Chapter) -> String {
        let (passed, total) = self.chapter_progress(chapter);
        let mut text = format!("{}  {passed}/{total}\n", chapter.label());
        let range = self.chapter_steps(chapter);
        let start = range.start;
        let digits = range.len().to_string().len();
        for index in range {
            let mark = if index == self.step {
                "▸"
            } else if self.passed[index] {
                "✔"
            } else {
                " "
            };
            text.push_str(&format!(
                "  {mark} {:>digits$}  {}\n",
                index - start + 1,
                self.steps[index].title.get()
            ));
        }
        // From another chapter, its steps are reached by naming it.
        let step = if chapter == self.current().chapter {
            "step N".to_owned()
        } else {
            format!("step {} N", chapter.key())
        };
        text.push_str(&t!(
            format!("\n{step} goes to a step · chapter lists the chapters"),
            format!("\n{step} で移動 · chapter で章の一覧")
        ));
        text
    }

    /// Every chapter with its progress.
    fn chapters_listing(&self) -> String {
        let current = self.current().chapter;
        let chapters = self.chapters();
        let width = chapters
            .iter()
            .map(|chapter| chapter.label().width())
            .max()
            .unwrap_or(0);
        let mut text = String::new();
        for chapter in chapters {
            let (passed, total) = self.chapter_progress(chapter);
            let mark = if chapter == current {
                "▸"
            } else if passed == total {
                "✔"
            } else {
                " "
            };
            let label = chapter.label();
            let pad = " ".repeat(width - label.width());
            text.push_str(&format!(
                "  {mark} {label}{pad}  {passed:>3}/{total:<3}  chapter {}\n",
                chapter.key()
            ));
        }
        text.push_str(t!(
            "\nchapter NAME moves to a chapter · steps lists its steps",
            "\nchapter NAME で章を移る · steps でその章の課題の一覧"
        ));
        text
    }

    /// Reads a chapter name typed after a command, or explains what is valid.
    fn chapter_arg(&self, command: &str, name: &str) -> Result<Chapter, String> {
        Chapter::find(name)
            .filter(|chapter| self.chapters().contains(chapter))
            .ok_or_else(|| {
                let names: Vec<&str> = self
                    .chapters()
                    .iter()
                    .map(|chapter| chapter.key())
                    .collect();
                let names = names.join(", ");
                t!(
                    format!("{command}: no chapter named {name}. Chapters: {names}"),
                    format!("{command}: {name} という章はありません。章: {names}")
                )
            })
    }

    fn submit(&mut self) {
        let line = self.editor.text();
        let command = line.trim().to_owned();
        self.editor.clear();
        self.history_index = None;
        self.draft.clear();
        self.scroll = Scroll::Bottom;
        if command.is_empty() {
            self.push("", "", Status::Note);
            return;
        }
        if self.history.last() != Some(&command) {
            self.history.push(command.clone());
        }
        let Some(words) = shlex::split(&command) else {
            self.push(
                &command,
                t!("Unclosed quote.", "引用符が閉じられていません。"),
                Status::Error,
            );
            return;
        };
        let args: Vec<&str> = words.iter().skip(1).map(String::as_str).collect();
        match words[0].as_str() {
            "help" | "man" => match args.first() {
                Some(name) => self.show_doc(&command, name),
                None if words[0] == "man" => self.push(
                    &command,
                    t!(
                        "man: name a detector (for example: man tx-origin)",
                        "man: detector の名前を指定してください（例: man tx-origin）"
                    ),
                    Status::Error,
                ),
                None => self.push(&command, shell::help(), Status::Note),
            },
            "next" | "prev" => {
                let forward = words[0] == "next";
                let target = if forward {
                    self.step + 1
                } else {
                    self.step.wrapping_sub(1)
                };
                if target < self.steps.len() {
                    self.go_to_step(target);
                } else {
                    let message = if forward {
                        t!("This is the last step.", "最後の課題です。")
                    } else {
                        t!("This is the first step.", "最初の課題です。")
                    };
                    self.push(&command, message, Status::Note);
                }
            }
            "steps" => {
                let chapter = match args.first() {
                    Some(name) => self.chapter_arg("steps", name),
                    None => Ok(self.current().chapter),
                };
                match chapter {
                    Ok(chapter) => {
                        let listing = self.steps_listing(chapter);
                        self.push(&command, listing, Status::Note);
                    }
                    Err(message) => self.push(&command, message, Status::Error),
                }
            }
            "step" => {
                // step N in this chapter, or step NAME N in another one.
                let (chapter, number) = match args.as_slice() {
                    [name, number] => (self.chapter_arg("step", name), Some(*number)),
                    [number] => (Ok(self.current().chapter), Some(*number)),
                    _ => (Ok(self.current().chapter), None),
                };
                let chapter = match chapter {
                    Ok(chapter) => chapter,
                    Err(message) => {
                        self.push(&command, message, Status::Error);
                        return;
                    }
                };
                let range = self.chapter_steps(chapter);
                match number.and_then(|value| value.parse::<usize>().ok()) {
                    Some(number) if (1..=range.len()).contains(&number) => {
                        self.go_to_step(range.start + number - 1);
                    }
                    _ => {
                        let total = range.len();
                        let label = chapter.label();
                        let message = t!(
                            format!("step: give a number from 1 to {total} ({label}). step NAME N goes to another chapter."),
                            format!("step: 1〜{total} の番号を指定してください（{label}）。step 章の名前 N で別の章へ移れます。")
                        );
                        self.push(&command, message, Status::Error);
                    }
                }
            }
            "chapter" | "chapters" => match args.first() {
                None => {
                    let listing = self.chapters_listing();
                    self.push(&command, listing, Status::Note);
                }
                Some(name) => match self.chapter_arg("chapter", name) {
                    Ok(chapter) => {
                        let range = self.chapter_steps(chapter);
                        let target = range
                            .clone()
                            .find(|index| !self.passed[*index])
                            .unwrap_or(range.start);
                        self.go_to_step(target);
                    }
                    Err(message) => self.push(&command, message, Status::Error),
                },
            },
            "clear" => self.clear_screen(),
            "exit" | "quit" | "logout" => self.quit = true,
            "trophy" => match args.first() {
                None if self.all_clear() => {
                    self.celebration = Some((Page::AllClear, Instant::now()));
                }
                None if self.chapter_clear(self.current().chapter) => {
                    let chapter = self.current().chapter;
                    self.celebration = Some((Page::Chapter(chapter), Instant::now()));
                }
                None => {
                    let left = self.steps.len() - self.passed_count();
                    let message = t!(
                        format!(
                            "trophy: {left} more step(s) to clear them all. A cleared chapter's page opens with trophy NAME.\n\n{}",
                            self.chapters_listing()
                        ),
                        format!(
                            "trophy: あと {left} 手順で全課題クリアです。クリアした章の画面は trophy NAME で開きます。\n\n{}",
                            self.chapters_listing()
                        )
                    );
                    self.push(&command, message, Status::Note);
                }
                Some(name) => match self.chapter_arg("trophy", name) {
                    Ok(chapter) if self.chapter_clear(chapter) => {
                        self.celebration = Some((Page::Chapter(chapter), Instant::now()));
                    }
                    Ok(chapter) => {
                        let (passed, total) = self.chapter_progress(chapter);
                        let left = total - passed;
                        let label = chapter.label();
                        let message = t!(
                            format!("trophy: {left} more step(s) to clear {label}."),
                            format!("trophy: {label} はあと {left} 手順でクリアです。")
                        );
                        self.push(&command, message, Status::Note);
                    }
                    Err(message) => self.push(&command, message, Status::Error),
                },
            },
            "ls" => {
                let (output, status) = self.list_files(args.first().copied().unwrap_or("."));
                self.push(&command, output, status);
            }
            "cat" => {
                if args.is_empty() {
                    self.push(
                        &command,
                        t!("cat: name a file.", "cat: ファイル名を指定してください。"),
                        Status::Error,
                    );
                }
                for arg in args {
                    match std::fs::read_to_string(self.workdir().join(arg)) {
                        Ok(content) => {
                            self.push(&command, output::reveal_hidden(&content), Status::Note)
                        }
                        Err(error) => {
                            self.push(&command, format!("cat: {arg}: {error}"), Status::Error);
                        }
                    }
                }
            }
            "less" | "view" => {
                let path = args.first().map(|arg| self.workdir().join(arg));
                match path {
                    Some(path) if path.is_file() => self.viewer = Some(SourceView::open(path)),
                    Some(_) => {
                        let message = t!(
                            format!("{}: no such file.", args[0]),
                            format!("{}: そのようなファイルはありません。", args[0])
                        );
                        self.push(&command, message, Status::Error);
                    }
                    None => self.open_viewer(),
                }
            }
            "answer" => {
                if self.current().expected == Expected::Answer {
                    let docs = match &self.docs {
                        Some(Ok(docs)) => Some(docs.as_slice()),
                        _ => None,
                    };
                    let verdict = grade::answer(self.current(), &words[1..], docs);
                    self.push(&command, "", Status::Note);
                    self.record(self.step, verdict);
                } else {
                    let message = t!(
                        "answer: this step asks no question. Challenges ask one in their first step.",
                        "answer: この課題には答える問いがありません。腕試しの最初の手順で使います。"
                    );
                    self.push(&command, message, Status::Error);
                }
            }
            "edit" | "reset" | "diff" | "solution" => self.challenge_command(&command, &words),
            "cd" => self.push(
                &command,
                t!(
                    "cd: each lesson has its own directory. Use next / prev to move between lessons.",
                    "cd: 作業場所は課題ごとに決まっています。課題は next / prev で移ります。"
                ),
                Status::Error,
            ),
            _ => self.run_external(&command),
        }
    }

    /// `edit`, `reset`, `diff` and `solution`, which work on the working copy
    /// of a challenge's `fix` step.
    fn challenge_command(&mut self, command: &str, words: &[String]) {
        let step = self.current();
        let (Some(original), Some(copy), Expected::Fix) =
            (self.original(), step.file(&self.root), step.expected)
        else {
            let message = t!(
                format!(
                    "{}: works in the fix step of a challenge. Lesson files stay as they are.",
                    words[0]
                ),
                format!(
                    "{}: 腕試しの「直す」手順で使います。課題のファイルは書き換えません。",
                    words[0]
                )
            );
            return self.push(command, message, Status::Error);
        };
        let name = copy
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default()
            .to_owned();
        match words[0].as_str() {
            "edit" => self.pending_edit = Some(copy),
            "reset" if words.get(1).map(String::as_str) == Some("--yes") => {
                match std::fs::copy(&original, &copy) {
                    Ok(_) => {
                        let message = t!(
                            format!("{name} is back as it was."),
                            format!("{name} を最初の状態に戻しました。")
                        );
                        self.push(command, message, Status::Note);
                        if let Some(source) = self.source.as_mut() {
                            source.refresh();
                        }
                    }
                    Err(error) => self.push(command, format!("reset: {error}"), Status::Error),
                }
            }
            "reset" => {
                let message = t!(
                    format!(
                        "reset puts {name} back as it was and throws away your changes. To do it, type reset --yes"
                    ),
                    format!(
                        "reset は {name} を最初の状態に戻し、あなたの変更を捨てます。戻すなら reset --yes と入力してください。"
                    )
                );
                self.push(command, message, Status::Note);
            }
            "diff" => {
                let read = |path: &Path| std::fs::read_to_string(path).unwrap_or_default();
                let changes = diff::unified(&read(&original), &read(&copy));
                let output = if changes.is_empty() {
                    t!(
                        format!("No changes to {name} yet. edit opens it in your editor."),
                        format!("{name} はまだ変更されていません。edit でエディタを開きます。")
                    )
                } else {
                    changes
                };
                self.push(command, output, Status::Note);
                self.scroll = Scroll::LatestCommand;
            }
            _ => match self.current().solution.as_deref() {
                Some(solution) if self.passed[self.step] => {
                    let mut viewer = SourceView::open(self.root.join(solution));
                    viewer.other = Some(copy);
                    self.viewer = Some(viewer);
                }
                Some(_) => {
                    let message = t!(
                        "solution opens once you clear this step. Stuck? diff shows what you changed, and help DETECTOR how to fix each finding.",
                        "solution はこの手順をクリアすると開けます。行き詰まったら、diff で自分の変更を、help DETECTOR で直し方を確かめてください。"
                    );
                    self.push(command, message, Status::Note);
                }
                None => {
                    let message = t!(
                        "solution: this challenge has no model solution.",
                        "solution: この腕試しには模範解答がありません。"
                    );
                    self.push(command, message, Status::Error);
                }
            },
        }
    }

    /// The documentation of detector `name`, or `None` while it is still loading.
    fn doc_output(&self, name: &str) -> Option<(String, Status)> {
        let detectors = match self.docs.as_ref()? {
            Ok(detectors) => detectors,
            Err(error) => return Some((error.clone(), Status::Error)),
        };
        Some(match docs::find(detectors, name) {
            Ok(detector) => (docs::render(detector), Status::Doc),
            Err(similar) => match similar.as_slice() {
                [] => (
                    t!(
                        format!(
                            "{name}: no such detector. slither --list-detectors shows them all."
                        ),
                        format!(
                            "{name}: その名前の detector はありません。slither --list-detectors で一覧を表示します。"
                        )
                    ),
                    Status::Error,
                ),
                [only] => {
                    let detector = docs::find(detectors, only).ok()?;
                    (docs::render(detector), Status::Doc)
                }
                several => (
                    t!(
                        format!(
                            "No detector is named {name}. Close matches:\n  {}",
                            several.join("\n  ")
                        ),
                        format!(
                            "{name} という detector はありません。近いもの:\n  {}",
                            several.join("\n  ")
                        )
                    ),
                    Status::Note,
                ),
            },
        })
    }

    fn show_doc(&mut self, command: &str, name: &str) {
        match self.doc_output(name) {
            Some((output, status)) => self.push(command, output, status),
            None => {
                self.push(
                    command,
                    t!(
                        "Loading the detector documentation…",
                        "detector の説明を読み込んでいます…"
                    ),
                    Status::Note,
                );
                let index = self.entries[self.step].len() - 1;
                self.pending_docs.push((self.step, index, name.to_owned()));
            }
        }
        // Documentation reads from the top, like a man page.
        self.scroll = Scroll::LatestCommand;
    }

    fn list_files(&self, arg: &str) -> (String, Status) {
        let Ok(entries) = std::fs::read_dir(self.workdir().join(arg)) else {
            return (
                t!(
                    format!("ls: {arg}: no such directory."),
                    format!("ls: {arg}: そのようなディレクトリはありません。")
                ),
                Status::Error,
            );
        };
        let mut names: Vec<String> = entries
            .filter_map(Result::ok)
            .filter_map(|entry| {
                let name = entry.file_name().into_string().ok()?;
                if name.starts_with('.') {
                    return None;
                }
                Some(if entry.path().is_dir() {
                    format!("{name}/")
                } else {
                    name
                })
            })
            .collect();
        names.sort();
        (names.join("  "), Status::Doc)
    }

    fn open_viewer(&mut self) {
        match &self.source {
            Some(source) => self.viewer = Some(source.clone()),
            None => {
                self.notice = Some(
                    t!("This step has no code.", "この課題にはコードがありません。").to_owned(),
                );
            }
        }
    }

    fn run_external(&mut self, command: &str) {
        let solc = self.current().solc.clone();
        match scan::spawn(&self.workdir(), command, solc.as_deref(), self.tx.clone()) {
            Ok(job) => {
                self.push(command, "", Status::Running);
                self.feedback[self.step] = None;
                self.running = Some(Running {
                    job,
                    step: self.step,
                    started: Instant::now(),
                });
            }
            Err(error) => self.push(command, error, Status::Error),
        }
    }

    pub fn running_since(&self) -> Option<Instant> {
        self.running.as_ref().map(|running| running.started)
    }

    fn receive(&mut self) -> bool {
        // A file edited in another window shows up in the code pane.
        let mut changed = self.source.as_mut().is_some_and(SourceView::refresh);
        if let Some(rx) = &self.version_rx
            && let Ok(result) = rx.try_recv()
        {
            self.slither_version = Some(result);
            self.version_rx = None;
            changed = true;
        }
        if let Some(rx) = &self.docs_rx
            && let Ok(result) = rx.try_recv()
        {
            self.docs = Some(result);
            self.docs_rx = None;
            for (step, index, name) in std::mem::take(&mut self.pending_docs) {
                if let Some((output, status)) = self.doc_output(&name)
                    && let Some(entry) = self.entries[step].get_mut(index)
                {
                    entry.output = output;
                    entry.status = status;
                }
            }
            changed = true;
        }
        while let Ok(message) = self.rx.try_recv() {
            changed = true;
            let Some(step) = self.running.as_ref().map(|running| running.step) else {
                continue;
            };
            let Some(entry) = self.entries[step].last_mut() else {
                continue;
            };
            match message {
                Message::Output(text) => entry.output.push_str(&text),
                Message::Finished(finish) => {
                    entry.status = finish.into();
                    self.running = None;
                    self.finish(step);
                }
            }
        }
        changed
    }

    /// Grades the command that just ended in `step` and points the code pane
    /// at what Slither found.
    fn finish(&mut self, step: usize) {
        let Some(entry) = self.entries[step].last() else {
            return;
        };
        let Status::Exited(status) = entry.status else {
            return;
        };
        if !is_slither(&entry.command) {
            return;
        }
        let output = scan::strip_ansi(&entry.output);
        let result = RunResult { output, status };
        let docs = match &self.docs {
            Some(Ok(docs)) => Some(docs.as_slice()),
            _ => None,
        };
        // On an `answer` step Slither is for looking around; `answer` grades.
        if self.steps[step].expected != Expected::Answer {
            let verdict =
                grade::evaluate(&self.steps[step], &self.root, &entry.command, &result, docs);
            self.record(step, verdict);
        }
        if step != self.step {
            return;
        }
        self.scroll = if self.steps[step].expected == Expected::Detectors {
            Scroll::LatestCommand
        } else {
            Scroll::Bottom
        };
        if let Some(source) = self.source.as_mut() {
            source.refresh();
        }
        if let Some(name) = self
            .source
            .as_ref()
            .map(|source| source.file_name().to_owned())
        {
            let marks = self.marks_for(&name);
            if let (Some(source), Some(first)) = (self.source.as_mut(), marks.points().first()) {
                source.selected = first - 1;
            }
        }
    }

    /// Records `verdict` on the latest entry of `step`, saves a clear and opens
    /// the completion page it earns.
    fn record(&mut self, step: usize, verdict: Result<(), String>) {
        let mut save_error = None;
        let was_all_clear = self.all_clear();
        let chapter = self.steps[step].chapter;
        let was_chapter_clear = self.chapter_clear(chapter);
        if verdict.is_ok() {
            self.passed[step] = true;
            self.progress.completed.insert(self.steps[step].id.clone());
            save_error = progress::save(&self.root, &self.progress).err();
        }
        self.feedback[step] = Some(verdict.clone());
        if let Some(entry) = self.entries[step].last_mut() {
            entry.verdict = Some(verdict);
        }
        if !was_all_clear && self.all_clear() {
            self.celebration = Some((Page::AllClear, Instant::now()));
        } else if !was_chapter_clear && self.chapter_clear(chapter) {
            self.celebration = Some((Page::Chapter(chapter), Instant::now()));
        }
        if let Some(error) = save_error {
            let message = t!(
                format!("Cannot save your progress: {error}"),
                format!("クリアを記録できません: {error}")
            );
            self.entries[step].push(Entry {
                command: String::new(),
                output: message,
                status: Status::Error,
                verdict: None,
            });
        }
    }

    fn handle_key(&mut self, key: KeyEvent) {
        if key.kind != KeyEventKind::Press {
            return;
        }
        self.notice = None;
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let shift = key.modifiers.contains(KeyModifiers::SHIFT);

        if let Some((_, opened)) = self.celebration {
            // Ignore keys typed just before the page appeared.
            if opened.elapsed() >= Duration::from_millis(800) {
                self.celebration = None;
            }
            return;
        }
        if self.opening.is_some() {
            match key.code {
                KeyCode::Char('c' | 'd') if ctrl => self.quit = true,
                KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
                _ => self.opening = None,
            }
            return;
        }
        if self.viewer.is_some() {
            self.handle_viewer_key(key.code, ctrl);
            return;
        }

        match key.code {
            KeyCode::F(2) => return self.open_viewer(),
            KeyCode::F(1) => return self.push("help", shell::help(), Status::Note),
            KeyCode::PageUp => return self.page(false),
            KeyCode::PageDown => return self.page(true),
            KeyCode::Up if shift => return self.scroll_by(-1),
            KeyCode::Down if shift => return self.scroll_by(1),
            _ => {}
        }

        if self.running.is_some() {
            match key.code {
                KeyCode::Char('c') if ctrl => {
                    if let Some(running) = &self.running {
                        running.job.cancel();
                    }
                }
                _ => {
                    self.notice = Some(
                        t!(
                            "Running. Ctrl+C stops it.",
                            "実行中です。Ctrl+C で止められます。"
                        )
                        .to_owned(),
                    );
                }
            }
            return;
        }

        // A shell jumps back to the prompt as soon as you type.
        self.scroll = Scroll::Bottom;
        let editor = &mut self.editor;
        match key.code {
            KeyCode::Char('c') if ctrl => {
                let line = editor.text();
                editor.clear();
                self.history_index = None;
                self.push(&line, "", Status::Interrupted);
                if line.is_empty() {
                    self.notice = Some(
                        t!(
                            "To quit, type exit or press Ctrl+D on an empty line",
                            "終了するには exit か、空の行で Ctrl+D"
                        )
                        .to_owned(),
                    );
                }
            }
            KeyCode::Char('d') if ctrl => {
                if editor.is_empty() {
                    self.quit = true;
                } else {
                    editor.delete();
                }
            }
            KeyCode::Char('l') if ctrl => self.clear_screen(),
            KeyCode::Char('a') if ctrl => editor.home(),
            KeyCode::Char('e') if ctrl => editor.end(),
            KeyCode::Char('b') if ctrl => editor.left(),
            KeyCode::Char('f') if ctrl => editor.right(),
            KeyCode::Char('u') if ctrl => editor.kill_to_start(),
            KeyCode::Char('k') if ctrl => editor.kill_to_end(),
            KeyCode::Char('w') if ctrl => editor.kill_word_back(),
            KeyCode::Char('h') if ctrl => editor.backspace(),
            KeyCode::Char('p') if ctrl => self.recall(true),
            KeyCode::Char('n') if ctrl => self.recall(false),
            KeyCode::Char('b') if alt => editor.word_left(),
            KeyCode::Char('f') if alt => editor.word_right(),
            KeyCode::Backspace if alt || ctrl => editor.kill_word_back(),
            KeyCode::Char(_) if ctrl || alt => {}
            KeyCode::Char(ch) => editor.insert(ch),
            KeyCode::Enter => self.submit(),
            KeyCode::Tab => {
                let workdir = self.workdir();
                let detectors = self.detectors();
                if let Some(candidates) = self.editor.complete(&workdir, &detectors) {
                    let line = self.editor.text();
                    self.push(&line, candidates.join("  "), Status::Doc);
                }
            }
            KeyCode::Backspace => editor.backspace(),
            KeyCode::Delete => editor.delete(),
            KeyCode::Left if ctrl || alt => editor.word_left(),
            KeyCode::Right if ctrl || alt => editor.word_right(),
            KeyCode::Left => editor.left(),
            KeyCode::Right => editor.right(),
            KeyCode::Home => editor.home(),
            KeyCode::End => editor.end(),
            KeyCode::Up => self.recall(true),
            KeyCode::Down => self.recall(false),
            _ => {}
        }
    }

    /// Keys of the full-screen code reader, after less.
    fn handle_viewer_key(&mut self, code: KeyCode, ctrl: bool) {
        let marks = self
            .viewer
            .as_ref()
            .map(|viewer| self.marks_for(viewer.file_name()))
            .unwrap_or_default();
        let Some(viewer) = self.viewer.as_mut() else {
            return;
        };
        let page = 10;
        match code {
            KeyCode::Esc | KeyCode::F(2) | KeyCode::Char('q') => self.viewer = None,
            KeyCode::Char('c') if ctrl => self.viewer = None,
            KeyCode::Char('d' | 'f') if ctrl => viewer.move_line(page),
            KeyCode::Char('u' | 'b') if ctrl => viewer.move_line(-page),
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Enter => viewer.move_line(1),
            KeyCode::Up | KeyCode::Char('k') => viewer.move_line(-1),
            KeyCode::PageDown | KeyCode::Char(' ') => viewer.move_line(page),
            KeyCode::PageUp | KeyCode::Char('b') => viewer.move_line(-page),
            KeyCode::Home | KeyCode::Char('g') => viewer.selected = 0,
            KeyCode::End | KeyCode::Char('G') => viewer.move_line(isize::MAX),
            KeyCode::Left | KeyCode::Char('h') => viewer.column = viewer.column.saturating_sub(4),
            KeyCode::Right | KeyCode::Char('l') => viewer.column += 4,
            KeyCode::Char('n') => viewer.jump_to_mark(&marks, true),
            KeyCode::Char('N') => viewer.jump_to_mark(&marks, false),
            KeyCode::Tab | KeyCode::BackTab => {
                if let Some(path) = viewer.sibling() {
                    let line = viewer.selected;
                    *viewer = SourceView::open(path);
                    viewer.move_line(line as isize);
                }
            }
            _ => {}
        }
    }

    fn handle_mouse(&mut self, mouse: MouseEvent) {
        let delta = match mouse.kind {
            MouseEventKind::ScrollUp => -3,
            MouseEventKind::ScrollDown => 3,
            _ => return,
        };
        if self.opening.is_some() || self.celebration.is_some() {
            return;
        }
        if let Some(viewer) = self.viewer.as_mut() {
            viewer.move_line(delta);
            return;
        }
        let over_code = self
            .code_area
            .get()
            .is_some_and(|area| area.contains(Position::new(mouse.column, mouse.row)));
        match self.source.as_mut() {
            Some(source) if over_code => source.move_line(delta),
            _ => self.scroll_by(delta),
        }
    }

    fn run(&mut self, terminal: &mut ratatui::DefaultTerminal) -> Result<(), Box<dyn Error>> {
        let mut dirty = true;
        let mut was_animating = false;
        while !self.quit {
            dirty |= self.receive();
            let animating = self.running.is_some()
                || self.celebration.is_some()
                || self
                    .opening
                    .is_some_and(|opened| opened.elapsed() < ui::OPENING_ANIMATION);
            // One more frame after an animation ends, so it settles on its last state.
            if dirty || animating || was_animating {
                terminal.draw(|frame| ui::draw(frame, self))?;
                dirty = false;
            }
            was_animating = animating;
            let wait = if animating { 60 } else { 250 };
            if event::poll(Duration::from_millis(wait))? {
                match event::read()? {
                    Event::Key(key) => self.handle_key(key),
                    Event::Mouse(mouse) => self.handle_mouse(mouse),
                    Event::Paste(text) if self.viewer.is_none() && self.running.is_none() => {
                        self.opening = None;
                        for ch in text.chars().filter(|ch| *ch != '\n' && *ch != '\r') {
                            self.editor.insert(if ch == '\t' { ' ' } else { ch });
                        }
                        self.scroll = Scroll::Bottom;
                    }
                    _ => {}
                }
                dirty = true;
            }
            if let Some(path) = self.pending_edit.take() {
                self.edit(terminal, &path)?;
                dirty = true;
            }
        }
        if let Some(running) = self.running.take() {
            running.job.cancel();
            let deadline = Instant::now() + Duration::from_secs(1);
            while Instant::now() < deadline {
                if let Ok(Message::Finished(_)) = self.rx.recv_timeout(Duration::from_millis(50)) {
                    break;
                }
            }
        }
        Ok(())
    }
}

impl App {
    /// Hands the terminal to the learner's editor ($VISUAL, $EDITOR or vi)
    /// to change `path`, then takes it back.
    fn edit(
        &mut self,
        terminal: &mut ratatui::DefaultTerminal,
        path: &Path,
    ) -> Result<(), Box<dyn Error>> {
        let editor = ["VISUAL", "EDITOR"]
            .iter()
            .filter_map(|name| std::env::var(name).ok())
            .find(|value| !value.trim().is_empty())
            .unwrap_or_else(|| "vi".to_owned());
        let mut words = shlex::split(&editor).unwrap_or_default();
        if words.is_empty() {
            words.push("vi".to_owned());
        }
        crossterm::execute!(
            std::io::stdout(),
            DisableMouseCapture,
            DisableBracketedPaste
        )?;
        ratatui::restore();
        let status = std::process::Command::new(&words[0])
            .args(&words[1..])
            .arg(path)
            .current_dir(path.parent().unwrap_or(Path::new(".")))
            .status();
        *terminal = ratatui::init();
        crossterm::execute!(std::io::stdout(), EnableMouseCapture, EnableBracketedPaste)?;
        terminal.clear()?;
        let command = "edit";
        let shown = path.strip_prefix(&self.root).unwrap_or(path).display();
        match status {
            Ok(status) if status.success() => {
                if let Some(source) = self.source.as_mut() {
                    source.refresh();
                }
                let message = t!(
                    "Saved changes show in the code pane. Run slither on the file to check them.",
                    "保存した変更はコード欄に出ます。slither で解析して確かめてください。"
                );
                self.push(command, message, Status::Note);
            }
            Ok(status) => {
                let message = t!(
                    format!("{} ended with {status}.", words[0]),
                    format!("{} が {status} で終了しました。", words[0])
                );
                self.push(command, message, Status::Error);
            }
            Err(error) => {
                let message = t!(
                    format!(
                        "Cannot start {}: {error}. Set EDITOR to your editor, or change {} in another window.",
                        words[0], shown
                    ),
                    format!(
                        "{} を起動できません: {error}。EDITOR に使うエディタを設定するか、別のウィンドウで {} を直してください。",
                        words[0], shown
                    )
                );
                self.push(command, message, Status::Error);
            }
        }
        Ok(())
    }
}

fn is_slither(command: &str) -> bool {
    command
        .split_whitespace()
        .find(|word| !word.starts_with("SOLC_VERSION="))
        == Some("slither")
}

fn find_root() -> Result<PathBuf, Box<dyn Error>> {
    let cwd = std::env::current_dir()?;
    cwd.ancestors()
        .find(|path| path.join("catalog.json").is_file())
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            t!(
                "catalog.json was not found. Run this inside the repository.",
                "catalog.json が見つかりません。リポジトリ内で実行してください。"
            )
            .into()
        })
}

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = crossterm::execute!(
            std::io::stdout(),
            DisableMouseCapture,
            DisableBracketedPaste
        );
        ratatui::restore();
    }
}

const USAGE_EN: &str = "\
Usage: ./lab [check] [--lang en|ja]
  ./lab          open the Slither lab in your terminal
  ./lab check    check that every step clears as expected (for contributors)
  --lang en|ja   choose the language; by default it follows LANG";

const USAGE_JA: &str = "\
使い方: ./lab [check] [--lang en|ja]
  ./lab          Slither の課題をターミナルで開く
  ./lab check    全課題が想定どおりにクリアできるか確かめる（課題を追加したときに使う）
  --lang en|ja   表示の言語を選ぶ（指定しなければ LANG に従う）";

/// What the command line asks for.
#[derive(Debug, PartialEq)]
enum Mode {
    Lab,
    Check,
    Help,
}

/// Reads `[check] [--lang en|ja] [-h]` in any order.
fn parse_args(args: &[String]) -> Result<(Mode, Option<i18n::Lang>), String> {
    let mut mode = Mode::Lab;
    let mut lang = None;
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let value = match arg.as_str() {
            "check" => {
                mode = Mode::Check;
                continue;
            }
            "-h" | "--help" => return Ok((Mode::Help, lang)),
            "--lang" => args.next().map(String::as_str),
            other => match other.strip_prefix("--lang=") {
                Some(value) => Some(value),
                None => return Err(format!("unknown argument: {other}")),
            },
        };
        lang = Some(
            value
                .and_then(i18n::Lang::parse)
                .ok_or("--lang takes en or ja")?,
        );
    }
    Ok((mode, lang))
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mode, lang) = match parse_args(&args) {
        Ok(parsed) => parsed,
        Err(error) => {
            eprintln!("{error}\n\n{USAGE_EN}");
            std::process::exit(2);
        }
    };
    i18n::set(lang.unwrap_or_else(|| i18n::Lang::from_locale(|name| std::env::var(name).ok())));
    if mode == Mode::Help {
        println!("{}", t!(USAGE_EN, USAGE_JA));
        return Ok(());
    }
    let root = find_root()?;
    let steps: Vec<Step> = serde_json::from_slice(&std::fs::read(root.join("catalog.json"))?)?;
    if steps.is_empty() {
        return Err(t!(
            "catalog.json has no steps.",
            "catalog.json に手順がありません。"
        )
        .into());
    }
    // Chapters must each be one run of steps, in the order of Chapter::ALL.
    let mut order = steps.iter().map(|step| step.chapter).collect::<Vec<_>>();
    order.dedup();
    let rank = |chapter: &Chapter| Chapter::ALL.iter().position(|c| c == chapter);
    if order
        .windows(2)
        .any(|pair| rank(&pair[0]) >= rank(&pair[1]))
    {
        return Err(t!(
            "catalog.json must list each chapter's steps together, in chapter order.",
            "catalog.json では、章ごとの手順を章の順にまとめて並べる必要があります。"
        )
        .into());
    }
    let unique_ids: std::collections::HashSet<_> = steps.iter().map(|step| &step.id).collect();
    if unique_ids.len() != steps.len() || steps.iter().any(|step| step.id.is_empty()) {
        return Err(t!(
            "Every id in catalog.json must be unique and non-empty.",
            "catalog.json の id は一意で空でない必要があります。"
        )
        .into());
    }
    if mode == Mode::Check {
        if !check::run(&root, &steps) {
            std::process::exit(1);
        }
        return Ok(());
    }
    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        return Err(t!(
            "Run ./lab in an interactive terminal.",
            "対話的なターミナルで ./lab を実行してください。"
        )
        .into());
    }
    let progress = progress::load(&root)?;
    let mut app = App::new(root, steps, progress);
    app.opening = Some(Instant::now());
    app.load_from_slither();
    let mut terminal = ratatui::init();
    let _guard = TerminalGuard;
    crossterm::execute!(std::io::stdout(), EnableMouseCapture, EnableBracketedPaste)?;
    app.run(&mut terminal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use model::{Chapter, Expected};

    fn step() -> Step {
        Step {
            id: String::new(),
            chapter: Chapter::Basics,
            title: Default::default(),
            instruction: Default::default(),
            target: None,
            solc: None,
            sample: None,
            explanation: Default::default(),
            detector: None,
            expected: Expected::Version,
            impact: Vec::new(),
            answer: Vec::new(),
            keep: Vec::new(),
            solution: None,
        }
    }

    fn app(steps: usize) -> App {
        App::new(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")),
            (0..steps).map(|_| step()).collect(),
            Progress::default(),
        )
    }

    fn key(app: &mut App, code: KeyCode, modifiers: KeyModifiers) {
        app.handle_key(KeyEvent::new(code, modifiers));
    }

    fn type_line(app: &mut App, text: &str) {
        for ch in text.chars() {
            key(app, KeyCode::Char(ch), KeyModifiers::NONE);
        }
        key(app, KeyCode::Enter, KeyModifiers::NONE);
    }

    #[test]
    fn arrows_edit_the_line_and_never_change_the_step() {
        let mut app = app(2);
        key(&mut app, KeyCode::Right, KeyModifiers::NONE);
        key(&mut app, KeyCode::Left, KeyModifiers::NONE);
        assert_eq!(app.step, 0);
        type_line(&mut app, "next");
        assert_eq!(app.step, 1);
        type_line(&mut app, "prev");
        assert_eq!(app.step, 0);
        type_line(&mut app, "step 2");
        assert_eq!(app.step, 1);
    }

    #[test]
    fn ctrl_c_abandons_the_line_and_ctrl_d_quits_only_when_empty() {
        let mut app = app(1);
        app.editor.set("slither --vers");
        key(&mut app, KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert!(app.editor.is_empty());
        assert!(!app.quit);
        assert_eq!(app.entries[0].last().unwrap().status, Status::Interrupted);
        assert_eq!(app.entries[0].last().unwrap().command, "slither --vers");

        app.editor.set("ab");
        app.editor.home();
        key(&mut app, KeyCode::Char('d'), KeyModifiers::CONTROL);
        assert_eq!(app.editor.text(), "b");
        assert!(!app.quit);
        app.editor.clear();
        key(&mut app, KeyCode::Char('d'), KeyModifiers::CONTROL);
        assert!(app.quit);
    }

    #[test]
    fn escape_does_not_quit() {
        let mut app = app(1);
        key(&mut app, KeyCode::Esc, KeyModifiers::NONE);
        assert!(!app.quit);
        type_line(&mut app, "exit");
        assert!(app.quit);
    }

    #[test]
    fn unknown_commands_answer_like_a_shell() {
        let mut app = app(1);
        type_line(&mut app, "python3 -V");
        let entry = app.entries[0].last().unwrap();
        assert_eq!(entry.status, Status::Error);
        assert!(entry.output.starts_with("python3: command not found"));
    }

    #[test]
    fn arguments_choose_the_mode_and_language() {
        let args = |list: &[&str]| -> Vec<String> { list.iter().map(|s| s.to_string()).collect() };
        assert_eq!(parse_args(&args(&[])), Ok((Mode::Lab, None)));
        assert_eq!(
            parse_args(&args(&["check", "--lang", "ja"])),
            Ok((Mode::Check, Some(i18n::Lang::Ja)))
        );
        assert_eq!(
            parse_args(&args(&["--lang=en"])),
            Ok((Mode::Lab, Some(i18n::Lang::En)))
        );
        assert_eq!(parse_args(&args(&["-h"])), Ok((Mode::Help, None)));
        assert!(parse_args(&args(&["--lang", "fr"])).is_err());
        assert!(parse_args(&args(&["--lang"])).is_err());
        assert!(parse_args(&args(&["start"])).is_err());
    }

    fn detector(check: &str) -> docs::Detector {
        docs::Detector {
            check: check.to_owned(),
            title: format!("About {check}"),
            impact: "High".to_owned(),
            confidence: "High".to_owned(),
            wiki_url: String::new(),
            description: String::new(),
            exploit_scenario: String::new(),
            recommendation: String::new(),
        }
    }

    #[test]
    fn help_shows_detector_documentation_once_it_has_loaded() {
        let mut app = app(1);
        type_line(&mut app, "help tx-origin");
        assert_eq!(app.entries[0][0].status, Status::Note);
        let (tx, rx) = mpsc::channel();
        app.docs_rx = Some(rx);
        tx.send(Ok(vec![
            detector("tx-origin"),
            detector("reentrancy-eth"),
            detector("reentrancy-no-eth"),
        ]))
        .unwrap();
        app.receive();
        assert_eq!(app.entries[0][0].status, Status::Doc);
        assert!(app.entries[0][0].output.contains("About tx-origin"));

        type_line(&mut app, "man origin");
        assert!(app.entries[0][1].output.contains("About tx-origin"));
        type_line(&mut app, "help reentrancy");
        assert!(
            app.entries[0][2]
                .output
                .contains("reentrancy-eth\n  reentrancy-no-eth")
        );
        type_line(&mut app, "help nothing");
        assert_eq!(app.entries[0][3].status, Status::Error);
    }

    /// Steps "a" "b" in Basics and "c" "d" "e" in High.
    fn chaptered(root: PathBuf, progress: Progress) -> App {
        let steps = ["a", "b", "c", "d", "e"]
            .iter()
            .enumerate()
            .map(|(index, id)| Step {
                id: (*id).to_owned(),
                chapter: if index < 2 {
                    Chapter::Basics
                } else {
                    Chapter::High
                },
                ..step()
            })
            .collect();
        App::new(root, steps, progress)
    }

    #[test]
    fn steps_and_step_count_within_the_chapter() {
        let mut app = chaptered(
            PathBuf::from(env!("CARGO_MANIFEST_DIR")),
            Progress::default(),
        );
        assert_eq!(app.chapters(), [Chapter::Basics, Chapter::High]);
        assert_eq!(app.chapter_steps(Chapter::High), 2..5);
        type_line(&mut app, "chapter high");
        assert_eq!(app.step, 2);
        type_line(&mut app, "step 3");
        assert_eq!(app.step, 4);
        type_line(&mut app, "step 4");
        assert_eq!(app.step, 4, "High has only three steps");
        type_line(&mut app, "step basics 2");
        assert_eq!(app.step, 1);
        type_line(&mut app, "step high 1");
        assert_eq!(app.step, 2);
        type_line(&mut app, "step nowhere 1");
        assert_eq!(app.step, 2);
        type_line(&mut app, "chapter b");
        assert_eq!(app.step, 0);
        type_line(&mut app, "chapter nowhere");
        assert_eq!(app.entries[0].last().unwrap().status, Status::Error);
    }

    #[test]
    fn clearing_a_chapter_opens_its_page() {
        let root = std::env::temp_dir().join(format!("slither-lab-chapter-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut progress = Progress::default();
        for id in ["c", "d"] {
            progress.completed.insert(id.to_owned());
        }
        let mut app = chaptered(root.clone(), progress);
        type_line(&mut app, "trophy high");
        assert!(app.celebration.is_none(), "High is not clear yet");
        app.entries[4].push(Entry {
            command: "slither --version".to_owned(),
            output: "0.11.6\n".to_owned(),
            status: Status::Exited(Some(0)),
            verdict: None,
        });
        app.finish(4);
        assert!(!app.all_clear());
        assert!(matches!(
            app.celebration,
            Some((Page::Chapter(Chapter::High), _))
        ));
        app.celebration = None;
        type_line(&mut app, "trophy high");
        assert!(matches!(
            app.celebration,
            Some((Page::Chapter(Chapter::High), _))
        ));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn clearing_the_last_step_opens_the_completion_page() {
        // Clearing saves progress, so give it a directory of its own.
        let root = std::env::temp_dir().join(format!("slither-lab-trophy-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let mut first = step();
        first.id = "a".to_owned();
        let mut second = step();
        second.id = "b".to_owned();
        let mut progress = Progress::default();
        progress.completed.insert("a".to_owned());
        let mut app = App::new(root.clone(), vec![first, second], progress);
        type_line(&mut app, "trophy");
        assert!(app.celebration.is_none());

        app.entries[1].push(Entry {
            command: "slither --version".to_owned(),
            output: "0.8.3\n".to_owned(),
            status: Status::Exited(Some(0)),
            verdict: None,
        });
        app.finish(1);
        assert!(app.all_clear());
        assert!(app.celebration.is_some());

        key(&mut app, KeyCode::Enter, KeyModifiers::NONE);
        assert!(app.celebration.is_some(), "a key right away is ignored");
        app.celebration = Some((Page::AllClear, Instant::now() - Duration::from_secs(1)));
        key(&mut app, KeyCode::Enter, KeyModifiers::NONE);
        assert!(app.celebration.is_none());
        type_line(&mut app, "trophy");
        assert!(app.celebration.is_some());
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn history_restores_the_unfinished_line() {
        let mut app = app(1);
        type_line(&mut app, "help");
        app.editor.set("sli");
        key(&mut app, KeyCode::Up, KeyModifiers::NONE);
        assert_eq!(app.editor.text(), "help");
        key(&mut app, KeyCode::Down, KeyModifiers::NONE);
        assert_eq!(app.editor.text(), "sli");
    }

    #[test]
    fn saved_progress_opens_the_first_uncleared_step() {
        let mut first = step();
        first.id = "intro-version".to_owned();
        let mut second = step();
        second.id = "intro-detectors".to_owned();
        let mut progress = Progress::default();
        progress.completed.insert(first.id.clone());
        let app = App::new(PathBuf::new(), vec![first, second], progress);
        assert_eq!(app.step, 1);
        assert_eq!(app.passed, vec![true, false]);
    }
}
