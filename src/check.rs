//! `./lab check`: runs the command that should clear each step and reports
//! whether it does, so a new lesson can be verified before it is shared.

use crate::docs;
use crate::grade;
use crate::model::Step;
use crate::scan::{self, Finish, Message, RunResult};
use std::collections::BTreeSet;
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
                let seconds = scan::TIMEOUT.as_secs();
                return Err(t!(
                    format!("Did not finish within {seconds} seconds."),
                    format!("{seconds} 秒で終わりませんでした。")
                ));
            }
            Ok(Message::Finished(Finish::Cancelled)) | Err(_) => {
                return Err(t!(
                    "The command stopped early.",
                    "コマンドが途中で止まりました。"
                )
                .to_owned());
            }
        }
    }
}

/// Detectors that have no lesson on purpose, with the reason in English and
/// Japanese. The README gives the same list.
const EXCLUDED: &[(&str, &str, &str)] = &[(
    "name-reused",
    "Slither runs it on Truffle projects only",
    "Slither は Truffle のプロジェクトでしか実行しない",
)];

/// What the lessons and the installed Slither disagree on.
#[derive(Debug, PartialEq)]
struct Coverage<'a> {
    /// Detectors Slither lists that no lesson teaches.
    untaught: Vec<&'a str>,
    /// Detectors lessons are graded on that Slither does not list.
    unknown: Vec<&'a str>,
}

fn coverage<'a>(listed: &[&'a str], taught: &[&'a str]) -> Coverage<'a> {
    let listed: BTreeSet<&str> = listed.iter().copied().collect();
    let taught: BTreeSet<&str> = taught.iter().copied().collect();
    let excluded: BTreeSet<&str> = EXCLUDED.iter().map(|(name, ..)| *name).collect();
    Coverage {
        untaught: listed
            .difference(&taught)
            .filter(|name| !excluded.contains(*name))
            .copied()
            .collect(),
        unknown: taught.difference(&listed).copied().collect(),
    }
}

/// Compares the lessons with the detectors the installed Slither lists, so a
/// Slither release that adds or renames a detector does not go unnoticed.
/// On success, gives how many detectors Slither lists and how many of them
/// have a lesson.
fn check_coverage(steps: &[Step]) -> Result<(usize, usize), Vec<String>> {
    let detectors = docs::load().map_err(|reason| vec![reason])?;
    let listed: Vec<&str> = detectors.iter().map(|d| d.check.as_str()).collect();
    let taught: Vec<&str> = steps.iter().filter_map(|s| s.detector.as_deref()).collect();
    let found = coverage(&listed, &taught);
    let mut problems = Vec::new();
    if !found.untaught.is_empty() {
        problems.push(t!(
            format!("No lesson for: {}", found.untaught.join(", ")),
            format!("課題のない detector: {}", found.untaught.join(", "))
        ));
    }
    if !found.unknown.is_empty() {
        problems.push(t!(
            format!(
                "Not in slither --list-detectors: {}",
                found.unknown.join(", ")
            ),
            format!(
                "slither --list-detectors にない detector: {}",
                found.unknown.join(", ")
            )
        ));
    }
    if problems.is_empty() {
        let taught = listed.iter().filter(|name| taught.contains(name)).count();
        Ok((listed.len(), taught))
    } else {
        Err(problems)
    }
}

/// Checks every step and prints one line for each, then checks that every
/// detector has a lesson. Returns whether all of it passes.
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
        let total = steps.len();
        println!(
            "{}",
            t!(
                format!("All {total} steps clear as expected."),
                format!("{total} 手順すべて、想定どおりにクリアできます。")
            )
        );
    } else {
        let total = steps.len();
        println!(
            "{}",
            t!(
                format!("{failures} of {total} steps do not clear."),
                format!("{total} 手順のうち {failures} 手順がクリアできません。")
            )
        );
    }
    match check_coverage(steps) {
        Ok((listed, taught)) => {
            println!(
                "{}",
                t!(
                    format!("{taught} of the {listed} detectors Slither lists have a lesson."),
                    format!(
                        "Slither の {listed} 個の detector のうち {taught} 個に課題があります。"
                    )
                )
            );
            for (name, en, ja) in EXCLUDED {
                println!(
                    "{}",
                    t!(
                        format!("  {name} is left out: {en}."),
                        format!("  {name} は対象外: {ja}。")
                    )
                );
            }
            failures == 0
        }
        Err(problems) => {
            for problem in problems {
                println!("{} {problem}", mark(false));
            }
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_listed_detector_needs_a_lesson_except_the_excluded() {
        let found = coverage(&["a", "b", "name-reused"], &["a", "b", "b"]);
        assert_eq!(
            found,
            Coverage {
                untaught: vec![],
                unknown: vec![]
            }
        );
    }

    #[test]
    fn reports_new_and_renamed_detectors() {
        let found = coverage(&["a", "new-one"], &["a", "old-name"]);
        assert_eq!(found.untaught, vec!["new-one"]);
        assert_eq!(found.unknown, vec!["old-name"]);
    }
}
