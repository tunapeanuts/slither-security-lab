//! `./lab check`: runs the command that should clear each step and reports
//! whether it does, so a new lesson can be verified before it is shared.

use crate::docs::{self, Detector};
use crate::grade;
use crate::model::{Expected, Step};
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
fn check_coverage(
    steps: &[Step],
    detectors: &Result<Vec<Detector>, String>,
) -> Result<(usize, usize), Vec<String>> {
    let detectors = detectors.as_ref().map_err(|reason| vec![reason.clone()])?;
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
    let detectors = docs::load();
    let docs = detectors.as_ref().ok().map(Vec::as_slice);
    let mut failures = 0;
    for step in steps {
        let (command, verdict) = match step.expected {
            Expected::Answer => check_answer(root, step, docs),
            Expected::Fix => check_solution(root, step, docs),
            _ => {
                let command = step.reference_command();
                let verdict = run_to_end(&step.workdir(root), &command, step.solc.as_deref())
                    .and_then(|result| grade::evaluate(step, root, &command, &result, docs));
                (command, verdict)
            }
        };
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
    match check_coverage(steps, &detectors) {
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

/// The detectors of the step's impact that report on `file`, from a run of
/// every detector, and the command that ran.
fn findings(
    file: &Path,
    step: &Step,
    docs: Option<&[Detector]>,
) -> (String, Result<Vec<String>, String>) {
    let name = file
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let command = format!("slither {name}");
    let workdir = file.parent().unwrap_or(Path::new("."));
    let found = run_to_end(workdir, &command, step.solc.as_deref()).and_then(|result| {
        grade::result_count(&result.output, None)?;
        let docs = docs.ok_or("slither --list-detectors-json failed.")?;
        let mut names: Vec<String> =
            grade::of_impact(&grade::reported(&result.output), &step.impacts(), docs)
                .into_iter()
                .map(str::to_owned)
                .collect();
        names.sort();
        Ok(names)
    });
    (command, found)
}

/// An `answer` step: its answer must be exactly what Slither reports.
fn check_answer(
    root: &Path,
    step: &Step,
    docs: Option<&[Detector]>,
) -> (String, Result<(), String>) {
    let Some(file) = step.file(root) else {
        return (String::new(), Err("No target.".to_owned()));
    };
    let (command, found) = findings(&file, step, docs);
    let verdict = found.and_then(|found| {
        let mut answer = step.answer.clone();
        answer.sort();
        if answer.is_empty() || found != answer {
            Err(format!(
                "Slither reports {}; the answer is {}.",
                found.join(", "),
                answer.join(", ")
            ))
        } else {
            Ok(())
        }
    });
    (command, verdict)
}

/// A `fix` step: its model solution must clear it, and the functions it has
/// to keep must be in both the original and the solution.
fn check_solution(
    root: &Path,
    step: &Step,
    docs: Option<&[Detector]>,
) -> (String, Result<(), String>) {
    let Some(solution) = step.solution.as_deref().map(|path| root.join(path)) else {
        return (String::new(), Err("No solution.".to_owned()));
    };
    let (command, found) = findings(&solution, step, docs);
    let command = format!(
        "{command}  ({})",
        step.solution.as_deref().unwrap_or_default()
    );
    let verdict = found.and_then(|left| {
        if !left.is_empty() {
            return Err(format!("The solution still has {}.", left.join(", ")));
        }
        let read = |path: &Path| std::fs::read_to_string(path).unwrap_or_default();
        let original = step
            .target
            .as_deref()
            .map(|t| read(&root.join(t)))
            .unwrap_or_default();
        let solution = read(&solution);
        let missing: Vec<&str> = step
            .keep
            .iter()
            .map(String::as_str)
            .filter(|name| !grade::declares(&original, name) || !grade::declares(&solution, name))
            .collect();
        if missing.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "Not in both the original and the solution: {}",
                missing.join(", ")
            ))
        }
    });
    (command, verdict)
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
