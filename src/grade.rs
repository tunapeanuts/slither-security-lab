use crate::docs::Detector;
use crate::model::{Expected, Step};
use crate::scan::{RunResult, parse_command};
use std::path::Path;

/// Whether `input`, which ended with `result`, clears `step`. `docs` gives
/// each detector's impact, which `fix` steps need.
pub fn evaluate(
    step: &Step,
    root: &Path,
    input: &str,
    result: &RunResult,
    docs: Option<&[Detector]>,
) -> Result<(), String> {
    let parsed = parse_command(input)?;
    if parsed.program != "slither" {
        return Err(t!(
            "Run a slither command.",
            "Slither のコマンドを実行してください。"
        )
        .to_owned());
    }
    if step.expected == Expected::Version {
        return if parsed.args == ["--version"]
            && result.status == Some(0)
            && !result.output.trim().is_empty()
        {
            Ok(())
        } else {
            Err(t!(
                "Check the output of slither --version.",
                "slither --version の出力を確認してください。"
            )
            .to_owned())
        };
    }
    if step.expected == Expected::Detectors {
        return if parsed.args == ["--list-detectors"]
            && result.status == Some(0)
            && result.output.contains("tx-origin")
            && result.output.contains("reentrancy-eth")
        {
            Ok(())
        } else {
            Err(t!(
                "Check the list from slither --list-detectors.",
                "slither --list-detectors の一覧を確認してください。"
            )
            .to_owned())
        };
    }

    let file = step.file(root).ok_or(t!(
        "This step has no target file.",
        "課題の対象ファイルが未設定です。"
    ))?;
    let target_path = file.canonicalize().map_err(|error| {
        t!(
            format!("Cannot read the target file: {error}"),
            format!("対象ファイルを読めません: {error}")
        )
    })?;
    let workdir = step.workdir(root);
    let input_path = parsed
        .args
        .iter()
        .find(|arg| arg.ends_with(".sol"))
        .map(|arg| workdir.join(arg).canonicalize());
    if !matches!(input_path, Some(Ok(path)) if path == target_path) {
        let filename = file
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        return Err(t!(
            format!("This step analyzes {filename}."),
            format!("この手順では {filename} を解析します。")
        ));
    }
    if step.expected == Expected::Fix {
        return fixed(step, &file, &parsed.args, result, docs);
    }

    let detector = step
        .detector
        .as_deref()
        .ok_or(t!("This step has no detector.", "detector が未設定です。"))?;
    let mut selected = None;
    let mut args = parsed.args.iter();
    while let Some(arg) = args.next() {
        if arg == "--detect" {
            selected = args.next().map(String::as_str);
        } else if let Some(value) = arg.strip_prefix("--detect=") {
            selected = Some(value);
        }
    }
    if selected != Some(detector) {
        return Err(t!(
            format!("Pass --detect {detector}."),
            format!("--detect {detector} を指定してください。")
        ));
    }

    let count = result_count(&result.output, Some(detector))?;
    match step.expected {
        Expected::Finding if count > 0 => Ok(()),
        Expected::Clean if count == 0 => Ok(()),
        Expected::Finding => Err(t!(
            "No results. Check the target file and the detector.",
            "警告が 0 件です。対象コードと detector を確認してください。"
        )
        .to_owned()),
        Expected::Clean => Err(t!(
            format!("{count} result(s) found. This step needs 0."),
            format!("警告が {count} 件あります。0 件になる解析が必要です。")
        )),
        Expected::Version | Expected::Detectors | Expected::Answer | Expected::Fix => {
            unreachable!()
        }
    }
}

/// The number at the end of Slither's "N result(s) found" line, or why the
/// analysis did not get that far.
pub fn result_count(output: &str, detector: Option<&str>) -> Result<usize, String> {
    output
        .lines()
        .rev()
        .find_map(|line| {
            line.split_once(" result(s) found")
                .and_then(|(before, _)| before.split_whitespace().last())
                .and_then(|word| word.parse::<usize>().ok())
        })
        .ok_or_else(|| {
            if let Some(version) = missing_solc(output) {
                t!(
                    format!("solc {version} is not installed. Run solc-select install {version} in another terminal, then try again."),
                    format!("solc {version} がインストールされていません。別の端末で solc-select install {version} を実行してから、もう一度試してください。")
                )
            } else if let (Some(detector), true) = (detector, output.contains("is not a detector")) {
                t!(
                    format!("There is no detector named {detector}. Your Slither may be too old (slither --version)."),
                    format!("{detector} という detector がありません。Slither が古い可能性があります（slither --version）。")
                )
            } else {
                t!(
                    "Cannot find the number of results. Check the output.",
                    "解析件数を確認できません。出力を確認してください。"
                )
                .to_owned()
            }
        })
}

/// The detectors named in Slither's "Detector: NAME" lines, once each.
pub fn reported(output: &str) -> Vec<&str> {
    let mut names: Vec<&str> = Vec::new();
    for line in output.lines() {
        if let Some(name) = line.trim().strip_prefix("Detector: ")
            && !names.contains(&name.trim())
        {
            names.push(name.trim());
        }
    }
    names
}

/// The detectors in `names` that Slither rates one of `impacts`.
pub fn of_impact<'a>(names: &[&'a str], impacts: &[&str], docs: &[Detector]) -> Vec<&'a str> {
    names
        .iter()
        .copied()
        .filter(|name| {
            docs.iter().any(|detector| {
                detector.check == *name && impacts.contains(&detector.impact.as_str())
            })
        })
        .collect()
}

/// Grades a run of every detector over the working copy of a `fix` step.
fn fixed(
    step: &Step,
    file: &Path,
    args: &[String],
    result: &RunResult,
    docs: Option<&[Detector]>,
) -> Result<(), String> {
    let impacts = step.impacts();
    let impact = step.impact_label();
    let narrowed = args.iter().any(|arg| {
        arg == "--detect"
            || arg.starts_with("--detect=")
            || arg == "--exclude"
            || arg.starts_with("--exclude=")
            || impacts
                .iter()
                .any(|impact| arg.eq_ignore_ascii_case(&format!("--exclude-{impact}")))
    });
    if narrowed {
        return Err(t!(
            "Run every detector: leave out --detect and --exclude.",
            "すべての detector で解析してください（--detect と --exclude は付けない）。"
        )
        .to_owned());
    }
    let count = result_count(&result.output, None)?;
    let found = reported(&result.output);
    if count > 0 && found.is_empty() {
        return Err(t!(
            "Cannot tell which detectors reported. This needs Slither 0.11.6 or later (slither --version).",
            "どの detector の警告か読み取れません。Slither 0.11.6 以降が必要です（slither --version）。"
        )
        .to_owned());
    }
    let docs = docs.ok_or(t!(
        "The detector documentation is still loading. Run it again in a moment.",
        "detector の説明を読み込んでいるところです。少し待ってからもう一度実行してください。"
    ))?;
    let left = of_impact(&found, &impacts, docs);
    if !left.is_empty() {
        let names = left.join(", ");
        return Err(t!(
            format!("{impact} findings are left: {names}"),
            format!("{impact} の警告が残っています: {names}")
        ));
    }
    let source = std::fs::read_to_string(file).map_err(|error| error.to_string())?;
    let missing: Vec<&str> = step
        .keep
        .iter()
        .map(String::as_str)
        .filter(|name| !declares(&source, name))
        .collect();
    if !missing.is_empty() {
        let names = missing.join(", ");
        return Err(t!(
            format!("Keep {names}: a fix makes them safe instead of removing them."),
            format!("{names} は残してください。消すのではなく、安全にするのが修正です。")
        ));
    }
    Ok(())
}

/// Whether `source` declares a function called `name`, outside comments.
pub fn declares(source: &str, name: &str) -> bool {
    let code = strip_comments(source);
    let mut rest = code.as_str();
    while let Some(index) = rest.find("function") {
        let before = rest[..index].chars().next_back();
        rest = &rest[index + "function".len()..];
        if before.is_some_and(|ch| ch.is_alphanumeric() || ch == '_') {
            continue;
        }
        let after = rest.trim_start();
        if let Some(tail) = after.strip_prefix(name)
            && tail.trim_start().starts_with('(')
            && rest.len() > after.len()
        {
            return true;
        }
    }
    false
}

fn strip_comments(source: &str) -> String {
    let mut out = String::with_capacity(source.len());
    let mut rest = source;
    while !rest.is_empty() {
        if let Some(tail) = rest.strip_prefix("//") {
            rest = tail.find('\n').map_or("", |index| &tail[index..]);
        } else if let Some(tail) = rest.strip_prefix("/*") {
            rest = tail.find("*/").map_or("", |index| &tail[index + 2..]);
            out.push(' ');
        } else {
            let ch = rest.chars().next().unwrap_or_default();
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    out
}

/// Grades `answer NAME…` on an `answer` step: the names must be exactly the
/// detectors of the step's impact that report on its target.
pub fn answer(step: &Step, names: &[String], docs: Option<&[Detector]>) -> Result<(), String> {
    let impacts = step.impacts();
    let impact = step.impact_label();
    let mut given: Vec<String> = Vec::new();
    for name in names.iter().flat_map(|arg| arg.split(',')) {
        let name = name.trim().to_lowercase();
        if !name.is_empty() && !given.contains(&name) {
            given.push(name);
        }
    }
    if given.is_empty() {
        return Err(t!(
            "answer: name the detectors, for example: answer reentrancy-eth tx-origin",
            "answer: detector の名前を並べてください（例: answer reentrancy-eth tx-origin）"
        )
        .to_owned());
    }
    let file = step
        .target
        .as_deref()
        .and_then(|target| Path::new(target).file_name())
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    let mut problems = Vec::new();
    for name in given.iter().filter(|name| !step.answer.contains(name)) {
        let known = docs.map(|docs| docs.iter().find(|detector| detector.check == *name));
        problems.push(match known {
            Some(None) => t!(
                format!("{name}: no such detector."),
                format!("{name}: その名前の detector はありません。")
            ),
            Some(Some(detector)) if !impacts.contains(&detector.impact.as_str()) => t!(
                format!("{name} is {}, not {impact}.", detector.impact),
                format!(
                    "{name} の影響度は {impact} ではなく {} です。",
                    detector.impact
                )
            ),
            _ => t!(
                format!("{name} reports nothing on {file}."),
                format!("{name} は {file} に警告を出しません。")
            ),
        });
    }
    let missing = step
        .answer
        .iter()
        .filter(|name| !given.contains(name))
        .count();
    if missing > 0 {
        problems.push(t!(
            format!("{missing} more {impact} detector(s) report on {file}."),
            format!("{file} に警告を出す {impact} の detector が、あと {missing} 個あります。")
        ));
    }
    if problems.is_empty() {
        Ok(())
    } else {
        // Japanese sentences end in 。 and need no space between them.
        Err(problems.join(t!(" ", "")))
    }
}

/// The version in solc-select's "Version '0.4.22' not installed" error.
fn missing_solc(output: &str) -> Option<&str> {
    let (before, _) = output.split_once("' not installed")?;
    let (_, version) = before.rsplit_once("Version '")?;
    Some(version)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Chapter;

    fn step(expected: Expected) -> Step {
        Step {
            id: "tx-origin-vulnerable".to_owned(),
            chapter: Chapter::Basics,
            title: Default::default(),
            instruction: Default::default(),
            target: Some("lessons/tx-origin/vulnerable.sol".to_owned()),
            solc: Some("0.8.20".to_owned()),
            sample: None,
            explanation: Default::default(),
            detector: Some("tx-origin".to_owned()),
            expected,
            impact: Vec::new(),
            answer: Vec::new(),
            keep: Vec::new(),
            solution: None,
        }
    }

    #[test]
    fn clear_requires_the_right_file_detector_and_result() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let found = RunResult {
            output: "vulnerable.sol analyzed (1 contracts with 1 detectors), 1 result(s) found"
                .to_owned(),
            status: Some(1),
        };
        let command = "slither vulnerable.sol --detect tx-origin";
        assert!(evaluate(&step(Expected::Finding), root, command, &found, None).is_ok());
        assert!(evaluate(&step(Expected::Clean), root, command, &found, None).is_err());
        assert!(
            evaluate(
                &step(Expected::Finding),
                root,
                "slither fixed.sol --detect tx-origin",
                &found,
                None
            )
            .is_err()
        );
        assert!(
            evaluate(
                &step(Expected::Finding),
                root,
                "slither vulnerable.sol --detect all",
                &found,
                None
            )
            .is_err()
        );
    }

    #[test]
    fn an_unknown_detector_points_at_the_slither_version() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let traceback = RunResult {
            output: "ValueError: Error: tx-origin is not a detector".to_owned(),
            status: Some(1),
        };
        let command = "slither vulnerable.sol --detect tx-origin";
        let error =
            evaluate(&step(Expected::Finding), root, command, &traceback, None).unwrap_err();
        assert!(error.contains("may be too old"), "{error}");
    }

    #[test]
    fn clean_result_clears_the_fixed_step() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let mut fixed = step(Expected::Clean);
        fixed.target = Some("lessons/tx-origin/fixed.sol".to_owned());
        let clean = RunResult {
            output: "fixed.sol analyzed (1 contracts with 1 detectors), 0 result(s) found"
                .to_owned(),
            status: Some(0),
        };
        assert!(
            evaluate(
                &fixed,
                root,
                "slither fixed.sol --detect=tx-origin",
                &clean,
                None
            )
            .is_ok()
        );
    }

    fn detector(check: &str, impact: &str) -> Detector {
        Detector {
            check: check.to_owned(),
            title: String::new(),
            impact: impact.to_owned(),
            confidence: String::new(),
            wiki_url: String::new(),
            description: String::new(),
            exploit_scenario: String::new(),
            recommendation: String::new(),
        }
    }

    fn challenge(expected: Expected) -> Step {
        Step {
            id: "challenge".to_owned(),
            chapter: Chapter::Challenge,
            target: Some("challenges/test/Box.sol".to_owned()),
            detector: None,
            impact: vec!["High".to_owned()],
            answer: vec!["reentrancy-eth".to_owned(), "unchecked-transfer".to_owned()],
            keep: vec!["take".to_owned()],
            ..step(expected)
        }
    }

    #[test]
    fn an_answer_must_name_exactly_the_reported_detectors() {
        let docs = [
            detector("reentrancy-eth", "High"),
            detector("unchecked-transfer", "High"),
            detector("tx-origin", "Medium"),
            detector("suicidal", "High"),
        ];
        let step = challenge(Expected::Answer);
        let ask = |names: &[&str]| {
            let names: Vec<String> = names.iter().map(|name| (*name).to_owned()).collect();
            answer(&step, &names, Some(&docs))
        };
        assert!(ask(&["unchecked-transfer", "reentrancy-eth"]).is_ok());
        assert!(ask(&["reentrancy-eth,unchecked-transfer"]).is_ok());
        assert!(ask(&["reentrancy-eth"]).unwrap_err().contains("1 more"));
        let error = ask(&["reentrancy-eth", "unchecked-transfer", "tx-origin"]).unwrap_err();
        assert!(error.contains("tx-origin is Medium"), "{error}");
        let error = ask(&["reentrancy-eth", "unchecked-transfer", "suicidal"]).unwrap_err();
        assert!(error.contains("suicidal reports nothing"), "{error}");
        assert!(ask(&["nope"]).unwrap_err().contains("no such detector"));
        assert!(ask(&[]).is_err());
    }

    #[test]
    fn a_fix_clears_with_no_findings_of_its_impact_and_its_functions_kept() {
        let unique = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("slither-lab-fix-{}-{unique}", std::process::id()));
        let step = challenge(Expected::Fix);
        let copy = step.file(&root).unwrap();
        assert!(copy.ends_with(".slither-lab-work/test/Box.sol"));
        std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
        let docs = [
            detector("reentrancy-eth", "High"),
            detector("timestamp", "Low"),
        ];
        let run = |output: &str, command: &str| {
            let result = RunResult {
                output: output.to_owned(),
                status: Some(0),
            };
            evaluate(&step, &root, command, &result, Some(&docs))
        };
        let low = "Detector: timestamp\nBox.sol analyzed (1 contracts with 100 detectors), 1 result(s) found";
        let high = "Detector: reentrancy-eth\nBox.sol analyzed (1 contracts with 100 detectors), 1 result(s) found";

        std::fs::write(&copy, "contract Box { function take() external {} }").unwrap();
        assert!(run(low, "slither Box.sol").is_ok());
        assert!(
            run(high, "slither Box.sol")
                .unwrap_err()
                .contains("reentrancy-eth")
        );
        assert!(run(low, "slither Box.sol --detect timestamp").is_err());
        assert!(run(low, "slither Box.sol --exclude-high").is_err());

        std::fs::write(&copy, "contract Box { // function take() external {}\n}").unwrap();
        assert!(run(low, "slither Box.sol").unwrap_err().contains("take"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_challenge_can_cover_several_impact_levels() {
        let docs = [
            detector("reentrancy-eth", "High"),
            detector("unchecked-transfer", "High"),
            detector("timestamp", "Low"),
            detector("solc-version", "Informational"),
        ];
        let mut step = challenge(Expected::Answer);
        step.impact = vec!["High".to_owned(), "Medium".to_owned(), "Low".to_owned()];
        step.answer.push("timestamp".to_owned());
        assert_eq!(step.impact_label(), "High / Medium / Low");
        let names = |names: &[&str]| -> Vec<String> {
            names.iter().map(|name| (*name).to_owned()).collect()
        };
        assert!(
            answer(
                &step,
                &names(&["reentrancy-eth", "unchecked-transfer", "timestamp"]),
                Some(&docs)
            )
            .is_ok()
        );
        let error = answer(
            &step,
            &names(&[
                "reentrancy-eth",
                "unchecked-transfer",
                "timestamp",
                "solc-version",
            ]),
            Some(&docs),
        )
        .unwrap_err();
        assert!(
            error.contains("solc-version is Informational, not High / Medium / Low"),
            "{error}"
        );
        assert_eq!(
            of_impact(
                &["reentrancy-eth", "timestamp", "solc-version"],
                &step.impacts(),
                &docs
            ),
            ["reentrancy-eth", "timestamp"]
        );
    }

    #[test]
    fn declares_finds_functions_outside_comments() {
        let source = "/* function gone() */\ncontract A {\n  function claim (uint a) external {}\n  function claimAll() external {}\n}";
        assert!(declares(source, "claim"));
        assert!(declares(source, "claimAll"));
        assert!(!declares(source, "gone"));
        assert!(!declares(source, "clai"));
    }

    #[test]
    fn a_missing_compiler_is_named() {
        let output = "argparse.ArgumentTypeError: \nVersion '0.4.22' not installed (set by SOLC_VERSION).\nRun `solc-select install 0.4.22`.";
        assert_eq!(missing_solc(output), Some("0.4.22"));
        assert_eq!(missing_solc("1 result(s) found"), None);
    }
}
