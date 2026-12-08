use crate::model::{Expected, Step};
use crate::scan::{RunResult, parse_command};
use std::path::Path;

pub fn evaluate(step: &Step, root: &Path, input: &str, result: &RunResult) -> Result<(), String> {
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

    let target = step.target.as_deref().ok_or(t!(
        "This step has no target file.",
        "課題の対象ファイルが未設定です。"
    ))?;
    let target_path = root.join(target).canonicalize().map_err(|error| {
        t!(
            format!("Cannot read the target file: {error}"),
            format!("対象ファイルを読めません: {error}")
        )
    })?;
    let workdir = root.join(Path::new(target).parent().unwrap_or(Path::new(".")));
    let input_path = parsed
        .args
        .iter()
        .find(|arg| arg.ends_with(".sol"))
        .map(|arg| workdir.join(arg).canonicalize());
    if !matches!(input_path, Some(Ok(path)) if path == target_path) {
        let filename = Path::new(target)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(target);
        return Err(t!(
            format!("This step analyzes {filename}."),
            format!("この手順では {filename} を解析します。")
        ));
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

    let count = result
        .output
        .lines()
        .rev()
        .find_map(|line| {
            line.split_once(" result(s) found")
                .and_then(|(before, _)| before.split_whitespace().last())
                .and_then(|word| word.parse::<usize>().ok())
        })
        .ok_or_else(|| {
            if let Some(version) = missing_solc(&result.output) {
                t!(
                    format!("solc {version} is not installed. Run solc-select install {version} in another terminal, then try again."),
                    format!("solc {version} がインストールされていません。別の端末で solc-select install {version} を実行してから、もう一度試してください。")
                )
            } else if result.output.contains("is not a detector") {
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
        })?;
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
        Expected::Version | Expected::Detectors => unreachable!(),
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
        assert!(evaluate(&step(Expected::Finding), root, command, &found).is_ok());
        assert!(evaluate(&step(Expected::Clean), root, command, &found).is_err());
        assert!(
            evaluate(
                &step(Expected::Finding),
                root,
                "slither fixed.sol --detect tx-origin",
                &found
            )
            .is_err()
        );
        assert!(
            evaluate(
                &step(Expected::Finding),
                root,
                "slither vulnerable.sol --detect all",
                &found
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
        let error = evaluate(&step(Expected::Finding), root, command, &traceback).unwrap_err();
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
        assert!(evaluate(&fixed, root, "slither fixed.sol --detect=tx-origin", &clean).is_ok());
    }

    #[test]
    fn a_missing_compiler_is_named() {
        let output = "argparse.ArgumentTypeError: \nVersion '0.4.22' not installed (set by SOLC_VERSION).\nRun `solc-select install 0.4.22`.";
        assert_eq!(missing_solc(output), Some("0.4.22"));
        assert_eq!(missing_solc("1 result(s) found"), None);
    }
}
