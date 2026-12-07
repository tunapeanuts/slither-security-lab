//! `./lab check`: runs the command that should clear each step and reports
//! whether it does, so a new lesson can be verified before it is shared.

use crate::grade;
use crate::model::Step;
use crate::scan::{self, Finish, Message, RunResult};
use std::io::IsTerminal;
use std::path::Path;
use std::sync::mpsc;

fn run_to_end(workdir: &Path, command: &str, solc: Option<&str>) -> Result<RunResult, String> {
    let (tx, rx) = mpsc::channel();
    let _job = scan::spawn(workdir, command, solc, tx)?;
    let mut output = String::new();
    loop {
        match rx.recv() {
            Ok(Message::Output(text)) => output.push_str(&text),
            Ok(Message::Finished(Finish::Exited(status))) => {
                return Ok(RunResult {
                    output: scan::strip_ansi(&output),
                    status,
                });
            }
            Ok(Message::Finished(Finish::TimedOut)) => {
                return Err(format!(
                    "{} 秒で終わりませんでした。",
                    scan::TIMEOUT.as_secs()
                ));
            }
            Ok(Message::Finished(Finish::Cancelled)) | Err(_) => {
                return Err("コマンドが途中で止まりました。".to_owned());
            }
        }
    }
}

/// Checks every step and prints one line for each. Returns whether all pass.
pub fn run(root: &Path, steps: &[Step]) -> bool {
    let width = steps.iter().map(|step| step.id.len()).max().unwrap_or(0);
    let colour = std::io::stdout().is_terminal();
    let mark = |ok: bool| match (ok, colour) {
        (true, true) => "\u{1b}[32m✔\u{1b}[0m",
        (false, true) => "\u{1b}[31m✘\u{1b}[0m",
        (true, false) => "✔",
        (false, false) => "✘",
    };
    let mut failures = 0;
    for step in steps {
        let command = step.reference_command();
        let verdict = run_to_end(&step.workdir(root), &command, step.solc.as_deref())
            .and_then(|result| grade::evaluate(step, root, &command, &result));
        match verdict {
            Ok(()) => println!("{} {:width$}  {command}", mark(true), step.id),
            Err(reason) => {
                failures += 1;
                println!("{} {:width$}  {command}", mark(false), step.id);
                println!("    {reason}");
            }
        }
    }
    println!();
    if failures == 0 {
        println!("{} 手順すべて、想定どおりにクリアできます。", steps.len());
    } else {
        println!(
            "{} 手順のうち {failures} 手順がクリアできません。",
            steps.len()
        );
    }
    failures == 0
}
