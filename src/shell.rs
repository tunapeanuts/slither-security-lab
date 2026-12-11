//! The prompt: line editing as in readline, and Tab completion.

use std::path::Path;

/// Commands the lab understands itself, besides `slither` and `solc`.
pub const BUILTINS: [&str; 17] = [
    "help", "next", "prev", "steps", "step", "chapter", "ls", "cat", "less", "clear", "trophy",
    "answer", "edit", "diff", "reset", "solution", "exit",
];

const PROGRAMS: [&str; 2] = ["slither", "solc"];

const SLITHER_FLAGS: [&str; 14] = [
    "--detect",
    "--exclude",
    "--exclude-dependencies",
    "--exclude-high",
    "--exclude-informational",
    "--exclude-low",
    "--exclude-medium",
    "--exclude-optimization",
    "--help",
    "--list-detectors",
    "--list-printers",
    "--print",
    "--show-ignored-findings",
    "--version",
];

const HELP_EN: &str = "\
Commands
  slither …  solc …   run in the directory of the current lesson
  help DETECTOR       official documentation of a detector (also man)
  next / prev         next / previous step
  steps [NAME]        the steps of this chapter, or of another
  step [NAME] N       go to step N of this chapter, or of another
  chapter [NAME]      list the chapters / go to one (basics, high, …)
  ls / cat FILE       list files / print a file
  less [FILE]         read the code full screen (also F2)
  clear               clear the screen (Ctrl+L)
  trophy [NAME]       the page of a cleared chapter, or of clearing them all
  exit                quit (Ctrl+D on an empty line)

Challenges
  answer NAME…        name the detectors that report (find step)
  edit                change your copy in $EDITOR (fix step)
  diff                what you changed
  reset --yes         start over from the original
  solution            the model solution, once cleared (Tab compares)

Keys
  Tab                 complete commands, files and detectors
  ↑ ↓  Ctrl+P Ctrl+N  history
  Ctrl+A  Ctrl+E      start / end of line
  Ctrl+←  Ctrl+→      move by word
  Ctrl+U  Ctrl+K      delete before / after the cursor
  Ctrl+W              delete the previous word
  Ctrl+C              discard the line, or stop the running command
  PgUp PgDn wheel     scroll back (typing jumps to the bottom)
  Shift+drag          select text to copy";

const HELP_JA: &str = "\
コマンド
  slither …  solc …   作業場所は表示中の課題のディレクトリ
  help DETECTOR       detector の公式の説明（man でも同じ）
  next / prev         次 / 前の課題へ
  steps [NAME]        この章（または別の章）の課題の一覧
  step [NAME] N       この章（または別の章）の N 番目の課題へ
  chapter [NAME]      章の一覧 / 章を移る（basics, high, …）
  ls / cat FILE       ファイルの一覧 / 中身を表示
  less [FILE]         コードを全画面で読む（F2 でも開く）
  clear               表示を消す（Ctrl+L）
  trophy [NAME]       クリアした章や全課題クリアの達成画面
  exit                終了（空の行で Ctrl+D）

腕試し
  answer NAME…        警告を出す detector を答える（見つける手順）
  edit                作業用のコピーを $EDITOR で直す（直す手順）
  diff                自分の変更を見る
  reset --yes         元のファイルからやり直す
  solution            クリア後に模範解答を見る（Tab で見比べる）

キー
  Tab                 補完（コマンド・ファイル・detector）
  ↑ ↓  Ctrl+P Ctrl+N  履歴
  Ctrl+A  Ctrl+E      行頭 / 行末へ
  Ctrl+←  Ctrl+→      単語単位で移動
  Ctrl+U  Ctrl+K      カーソルより前 / 後ろを消す
  Ctrl+W              直前の単語を消す
  Ctrl+C              入力を取り消す・実行中のコマンドを止める
  PgUp PgDn ホイール  出力をさかのぼる（文字を打つと最下行へ）
  Shift+ドラッグ      文字を選択してコピー";

pub fn help() -> &'static str {
    t!(HELP_EN, HELP_JA)
}

/// The text being typed at the prompt and the cursor inside it.
#[derive(Default)]
pub struct LineEditor {
    chars: Vec<char>,
    cursor: usize,
}

impl LineEditor {
    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn is_empty(&self) -> bool {
        self.chars.is_empty()
    }

    pub fn set(&mut self, text: &str) {
        self.chars = text.chars().collect();
        self.cursor = self.chars.len();
    }

    pub fn clear(&mut self) {
        self.set("");
    }

    pub fn insert(&mut self, ch: char) {
        self.chars.insert(self.cursor, ch);
        self.cursor += 1;
    }

    pub fn backspace(&mut self) {
        if self.cursor > 0 {
            self.cursor -= 1;
            self.chars.remove(self.cursor);
        }
    }

    pub fn delete(&mut self) {
        if self.cursor < self.chars.len() {
            self.chars.remove(self.cursor);
        }
    }

    pub fn left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub fn right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.chars.len());
    }

    pub fn home(&mut self) {
        self.cursor = 0;
    }

    pub fn end(&mut self) {
        self.cursor = self.chars.len();
    }

    fn word_start(&self) -> usize {
        let mut index = self.cursor;
        while index > 0 && self.chars[index - 1].is_whitespace() {
            index -= 1;
        }
        while index > 0 && !self.chars[index - 1].is_whitespace() {
            index -= 1;
        }
        index
    }

    pub fn word_left(&mut self) {
        self.cursor = self.word_start();
    }

    pub fn word_right(&mut self) {
        let mut index = self.cursor;
        while index < self.chars.len() && self.chars[index].is_whitespace() {
            index += 1;
        }
        while index < self.chars.len() && !self.chars[index].is_whitespace() {
            index += 1;
        }
        self.cursor = index;
    }

    pub fn kill_word_back(&mut self) {
        let start = self.word_start();
        self.chars.drain(start..self.cursor);
        self.cursor = start;
    }

    pub fn kill_to_start(&mut self) {
        self.chars.drain(..self.cursor);
        self.cursor = 0;
    }

    pub fn kill_to_end(&mut self) {
        self.chars.truncate(self.cursor);
    }

    /// Completes the word before the cursor. Returns the candidates to list
    /// when several remain and none can be added, as a shell does.
    pub fn complete(&mut self, workdir: &Path, detectors: &[String]) -> Option<Vec<String>> {
        let line: String = self.chars[..self.cursor].iter().collect();
        let (from, candidates, space) = candidates(&line, workdir, detectors);
        let stem: String = self.chars[from..self.cursor].iter().collect();
        let matches: Vec<String> = candidates
            .into_iter()
            .filter(|candidate| candidate.starts_with(&stem))
            .collect();
        let replacement = match matches.as_slice() {
            [] => return None,
            [only] => {
                let mut text = only.clone();
                if space && !only.ends_with('/') {
                    text.push(' ');
                }
                text
            }
            [first, rest @ ..] => {
                let common = rest.iter().fold(first.clone(), |common, candidate| {
                    common
                        .chars()
                        .zip(candidate.chars())
                        .take_while(|(a, b)| a == b)
                        .map(|(a, _)| a)
                        .collect()
                });
                if common.chars().count() <= stem.chars().count() {
                    return Some(matches);
                }
                common
            }
        };
        let tail: Vec<char> = self.chars.drain(from..).skip(self.cursor - from).collect();
        self.chars.extend(replacement.chars());
        self.cursor = self.chars.len();
        if space && tail.first() == Some(&' ') && self.chars.last() == Some(&' ') {
            self.chars.pop();
            self.cursor -= 1;
        }
        self.chars.extend(tail);
        None
    }
}

/// Finds what the word ending at the end of `line` could become.
/// Returns where the word starts (in chars), the full candidates for it,
/// and whether a unique match should be followed by a space.
fn candidates(line: &str, workdir: &Path, detectors: &[String]) -> (usize, Vec<String>, bool) {
    let word_start = line
        .char_indices()
        .rev()
        .find(|(_, ch)| ch.is_whitespace())
        .map_or(0, |(index, ch)| index + ch.len_utf8());
    let word = &line[word_start..];
    let char_index = |byte: usize| line[..byte].chars().count();
    let before: Vec<&str> = line[..word_start]
        .split_whitespace()
        .skip_while(|word| word.starts_with("SOLC_VERSION="))
        .collect();

    let Some(program) = before.first().copied() else {
        let names = BUILTINS
            .iter()
            .chain(PROGRAMS.iter())
            .map(|name| (*name).to_owned())
            .collect();
        return (char_index(word_start), names, true);
    };

    if program == "answer" && !before.is_empty() {
        let list_start = word.rfind(',').map_or(0, |index| index + 1);
        let mut names: Vec<String> = detectors.to_vec();
        names.sort();
        names.dedup();
        return (char_index(word_start + list_start), names, true);
    }
    if program == "reset" && before.len() == 1 {
        return (char_index(word_start), vec!["--yes".to_owned()], true);
    }
    if matches!(program, "help" | "man") && before.len() == 1 {
        let mut names: Vec<String> = detectors.to_vec();
        names.sort();
        names.dedup();
        return (char_index(word_start), names, true);
    }
    if matches!(
        program,
        "chapter" | "chapters" | "steps" | "step" | "trophy"
    ) && before.len() == 1
    {
        let names = crate::model::Chapter::ALL
            .iter()
            .map(|chapter| chapter.key().to_owned())
            .collect();
        return (char_index(word_start), names, true);
    }
    if before.last() == Some(&"--detect") || word.starts_with("--detect=") {
        let list_start = word.rfind(['=', ',']).map_or(0, |index| index + 1);
        let mut names: Vec<String> = detectors.to_vec();
        names.sort();
        names.dedup();
        return (char_index(word_start + list_start), names, true);
    }
    if program == "slither" && word.starts_with('-') {
        let flags = SLITHER_FLAGS
            .iter()
            .map(|flag| (*flag).to_owned())
            .collect();
        return (char_index(word_start), flags, true);
    }

    let (directory, stem_start) = word
        .rfind('/')
        .map_or(("", 0), |index| (&word[..=index], index + 1));
    let only_solidity = matches!(program, "slither" | "solc");
    let show_hidden = word[stem_start..].starts_with('.');
    let Ok(entries) = std::fs::read_dir(workdir.join(directory)) else {
        return (0, Vec::new(), true);
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let is_dir = entry.path().is_dir();
            if name.starts_with('.') && !show_hidden {
                return None;
            }
            if only_solidity && !is_dir && !name.ends_with(".sol") {
                return None;
            }
            Some(if is_dir { format!("{name}/") } else { name })
        })
        .collect();
    names.sort();
    (char_index(word_start + stem_start), names, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn lesson_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("lessons/tx-origin")
    }

    fn complete(text: &str) -> (String, Option<Vec<String>>) {
        let mut editor = LineEditor::default();
        editor.set(text);
        let listed = editor.complete(&lesson_dir(), &["tx-origin".to_owned()]);
        (editor.text(), listed)
    }

    #[test]
    fn completes_commands_files_flags_and_detectors() {
        assert_eq!(complete("sli").0, "slither ");
        assert_eq!(complete("slither v").0, "slither vulnerable.sol ");
        assert_eq!(
            complete("slither vulnerable.sol --det").0,
            "slither vulnerable.sol --detect "
        );
        assert_eq!(
            complete("slither x.sol --detect tx").0,
            "slither x.sol --detect tx-origin "
        );
        assert_eq!(
            complete("slither x.sol --detect=tx").0,
            "slither x.sol --detect=tx-origin "
        );
        assert_eq!(complete("cat R").0, "cat README.");
        assert_eq!(complete("cat README.j").0, "cat README.ja.md ");
        assert_eq!(complete("help tx").0, "help tx-origin ");
    }

    #[test]
    fn ambiguous_completion_lists_the_candidates() {
        let (text, listed) = complete("s");
        assert_eq!(text, "s");
        assert_eq!(
            listed.unwrap(),
            ["steps", "step", "solution", "slither", "solc"]
        );
    }

    #[test]
    fn completion_in_the_middle_keeps_the_rest_of_the_line() {
        let mut editor = LineEditor::default();
        editor.set("slither v --detect tx-origin");
        editor.cursor = "slither v".len();
        editor.complete(&lesson_dir(), &[]);
        assert_eq!(editor.text(), "slither vulnerable.sol --detect tx-origin");
        assert_eq!(editor.cursor(), "slither vulnerable.sol".len());
    }

    #[test]
    fn readline_style_editing() {
        let mut editor = LineEditor::default();
        editor.set("slither vulnerable.sol --detect");
        editor.kill_word_back();
        assert_eq!(editor.text(), "slither vulnerable.sol ");
        editor.word_left();
        assert_eq!(editor.cursor(), "slither ".len());
        editor.kill_to_end();
        assert_eq!(editor.text(), "slither ");
        editor.kill_to_start();
        assert!(editor.is_empty());
    }
}
