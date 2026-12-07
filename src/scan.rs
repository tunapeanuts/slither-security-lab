use std::io::{BufRead, BufReader, ErrorKind, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::time::{Duration, Instant};

/// A command still running after this long is stopped.
pub const TIMEOUT: Duration = Duration::from_secs(180);

pub struct RunResult {
    pub output: String,
    pub status: Option<i32>,
}

/// Sent from a running command to the UI, in order: output lines, then one `Finished`.
pub enum Message {
    Output(String),
    Finished(Finish),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Finish {
    Exited(Option<i32>),
    Cancelled,
    TimedOut,
}

/// A handle to stop a running command.
pub struct Job {
    cancel: Arc<AtomicBool>,
}

impl Job {
    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

pub(crate) struct ParsedCommand {
    pub(crate) program: String,
    pub(crate) args: Vec<String>,
    solc_version: Option<String>,
}

pub(crate) fn parse_command(input: &str) -> Result<ParsedCommand, String> {
    let mut words =
        shlex::split(input).ok_or(t!("Unclosed quote.", "引用符が閉じられていません。"))?;
    if words.is_empty() {
        return Err(t!("Type a command.", "コマンドを入力してください。").to_owned());
    }
    if words
        .iter()
        .any(|word| matches!(word.as_str(), "|" | ">" | "<" | "&&" | ";"))
    {
        return Err(t!(
            "Pipes and redirections are not supported.",
            "パイプとリダイレクトは使えません。"
        )
        .to_owned());
    }
    let solc_version = if words[0].starts_with("SOLC_VERSION=") {
        let value = words
            .remove(0)
            .trim_start_matches("SOLC_VERSION=")
            .to_owned();
        if value.is_empty() {
            return Err(t!(
                "SOLC_VERSION needs a value.",
                "SOLC_VERSION の値を指定してください。"
            )
            .to_owned());
        }
        Some(value)
    } else {
        None
    };
    if words.is_empty() {
        return Err(t!(
            "Type a slither command.",
            "Slither のコマンドを入力してください。"
        )
        .to_owned());
    }
    let program = words.remove(0);
    if !matches!(program.as_str(), "slither" | "solc") {
        return Err(t!(
            format!("{program}: command not found. Type help to see what you can run."),
            format!("{program}: コマンドが見つかりません。help で使えるコマンドを表示します。")
        ));
    }
    Ok(ParsedCommand {
        program,
        args: words,
        solc_version,
    })
}

/// Starts `input` in `workdir` and streams its output to `tx`.
/// stdout and stderr arrive interleaved, as they would in a terminal.
pub fn spawn(
    workdir: &Path,
    input: &str,
    default_solc: Option<&str>,
    tx: Sender<Message>,
) -> Result<Job, String> {
    let parsed = parse_command(input)?;
    let mut command = Command::new(&parsed.program);
    command.args(&parsed.args).current_dir(workdir);
    if let Some(version) = parsed.solc_version.as_deref().or(default_solc) {
        command.env("SOLC_VERSION", version);
    }
    start(command, tx).map_err(|error| match error.kind() {
        ErrorKind::NotFound => t!(
            format!(
                "{}: command not found. See Setup in the README.",
                parsed.program
            ),
            format!(
                "{}: コマンドが見つかりません。README.ja.md の「準備」を確認してください。",
                parsed.program
            )
        ),
        _ => t!(
            format!("{}: cannot start: {error}", parsed.program),
            format!("{}: 起動できません: {error}", parsed.program)
        ),
    })
}

fn start(mut command: Command, tx: Sender<Message>) -> std::io::Result<Job> {
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let streams: [Option<Box<dyn Read + Send>>; 2] = [
        child
            .stdout
            .take()
            .map(|stream| Box::new(stream) as Box<dyn Read + Send>),
        child
            .stderr
            .take()
            .map(|stream| Box::new(stream) as Box<dyn Read + Send>),
    ];
    let readers: Vec<_> = streams
        .into_iter()
        .flatten()
        .map(|stream| {
            let tx = tx.clone();
            std::thread::spawn(move || {
                let mut reader = BufReader::new(stream);
                let mut line = Vec::new();
                loop {
                    line.clear();
                    match reader.read_until(b'\n', &mut line) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => {
                            let text = String::from_utf8_lossy(&line).into_owned();
                            if tx.send(Message::Output(text)).is_err() {
                                break;
                            }
                        }
                    }
                }
            })
        })
        .collect();

    let cancel = Arc::new(AtomicBool::new(false));
    let requested = Arc::clone(&cancel);
    std::thread::spawn(move || {
        let started = Instant::now();
        let finish = loop {
            match child.try_wait() {
                Ok(Some(status)) => break Finish::Exited(status.code()),
                Ok(None) => {}
                Err(_) => break Finish::Exited(None),
            }
            let stop = if requested.load(Ordering::Relaxed) {
                Some(Finish::Cancelled)
            } else if started.elapsed() >= TIMEOUT {
                Some(Finish::TimedOut)
            } else {
                None
            };
            if let Some(stop) = stop {
                kill(&mut child);
                break stop;
            }
            std::thread::sleep(Duration::from_millis(25));
        };
        for reader in readers {
            let _ = reader.join();
        }
        let _ = tx.send(Message::Finished(finish));
    });
    Ok(Job { cancel })
}

/// Stops the command together with anything it started, such as solc.
fn kill(child: &mut Child) {
    #[cfg(unix)]
    let _ = Command::new("kill")
        .args(["-KILL", "--", &format!("-{}", child.id())])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    let _ = child.kill();
    let _ = child.wait();
}

pub fn strip_ansi(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut clean = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == 0x1b && bytes.get(i + 1) == Some(&b'[') {
            i += 2;
            while i < bytes.len() && !(0x40..=0x7e).contains(&bytes[i]) {
                i += 1;
            }
            i += 1;
        } else {
            clean.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&clean).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn accepts_tutorial_command_without_a_shell() {
        let parsed =
            parse_command("SOLC_VERSION=0.8.20 slither lessons/a.sol --detect tx-origin").unwrap();
        assert_eq!(parsed.program, "slither");
        assert_eq!(parsed.solc_version.as_deref(), Some("0.8.20"));
        assert_eq!(parsed.args[0], "lessons/a.sol");
    }

    #[test]
    fn rejects_other_programs_like_a_shell() {
        let error = parse_command("python3 -V").err().unwrap();
        assert!(error.starts_with("python3: command not found"));
    }

    #[test]
    fn keeps_the_output_text() {
        assert_eq!(strip_ansi("\u{1b}[93mwarning\u{1b}[0m\n"), "warning\n");
    }

    fn collect(rx: &mpsc::Receiver<Message>) -> (String, Finish) {
        let mut output = String::new();
        loop {
            match rx.recv_timeout(Duration::from_secs(5)).unwrap() {
                Message::Output(text) => output.push_str(&text),
                Message::Finished(finish) => return (output, finish),
            }
        }
    }

    #[test]
    fn output_arrives_before_the_exit_status() {
        let (tx, rx) = mpsc::channel();
        let mut command = Command::new("sh");
        command.args(["-c", "echo out; echo err >&2; exit 3"]);
        start(command, tx).unwrap();
        let (output, finish) = collect(&rx);
        assert!(output.contains("out\n") && output.contains("err\n"));
        assert_eq!(finish, Finish::Exited(Some(3)));
    }

    #[test]
    fn cancel_stops_the_command_and_its_children() {
        let (tx, rx) = mpsc::channel();
        let mut command = Command::new("sh");
        command.args(["-c", "echo started; sleep 30 & sleep 30"]);
        let job = start(command, tx).unwrap();
        let started = Instant::now();
        assert!(matches!(
            rx.recv_timeout(Duration::from_secs(5)),
            Ok(Message::Output(_))
        ));
        job.cancel();
        let (_, finish) = collect(&rx);
        assert_eq!(finish, Finish::Cancelled);
        assert!(started.elapsed() < Duration::from_secs(5));
    }

    #[test]
    fn missing_program_is_reported_without_panicking() {
        let (tx, _rx) = mpsc::channel();
        let error = spawn(Path::new("/nonexistent-dir"), "solc --version", None, tx)
            .err()
            .unwrap();
        assert!(error.starts_with("solc:"));
    }
}
