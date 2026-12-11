# Contributing to Slither Security Lab

English | [日本語](CONTRIBUTING.ja.md)

Thank you for helping this lab grow.
We welcome contributions such as:

- New lessons (detectors)
- Better lesson text and READMEs, and typo fixes
- Better English and Japanese translations
- Bug reports and fixes
- Reports of anything that is hard to use

Everyone taking part is expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

Small fixes can go straight to a pull request without an issue.
For a new lesson or a larger change, please open an issue first so that work does not overlap.

## Development environment

On top of the Setup section of the README, you need Rust 1.88 or later.
Lesson results can change with the versions of Slither and solc, so the lessons are checked with these:

| Tool | Version |
| --- | --- |
| Python | 3.10 |
| slither-analyzer | 0.11.6 |
| crytic-compile | 0.4.2 |
| solc-select | 1.2.0 |
| solc | 0.8.20 (also 0.8.24, 0.5.17, 0.5.9, 0.4.26, 0.4.22, 0.4.4 for some lessons) |

## Adding a lesson

A lesson is a pair of contracts, a vulnerable one and a fixed one, and takes two steps in `catalog.json`.
The vulnerable step clears when the detector reports at least one warning; the fixed step clears when it reports none.

### 1. Pick a detector

Every detector in Slither 0.11.6 already has a lesson, except `name-reused`.
New lessons come from detectors that a newer Slither adds; `./lab check` lists the ones without a lesson (see [Moving to a newer Slither](#moving-to-a-newer-slither)).
To improve the lesson of a detector that already has one, change that lesson instead of adding a second.
Read about it with `help <detector>` inside the lab, or in the [Detector Documentation](https://github.com/crytic/slither/wiki/Detector-Documentation).

- The lesson goes in the chapter for the detector's impact, as `slither --list-detectors` shows it. Basics is the fixed introduction and is not extended
- Show the danger in a short contract, with one clear fix that brings the warnings down to zero
- If a detector cannot be reproduced in a lesson, list it with the reason in the README and in `EXCLUDED` in `src/check.rs` instead (as `name-reused` is)

### 2. Write the contracts

Create a directory under `lessons/` named after the detector.

```text
lessons/<detector>/
├── README.md       English
├── README.ja.md    Japanese
├── vulnerable.sol
└── fixed.sol
```

Follow these rules for the contracts:

- Start with `// SPDX-License-Identifier: AGPL-3.0-only` and `pragma solidity 0.8.20;`
- Use an older compiler only when the detector needs it, for example for a compiler bug or a rule that later compilers enforce. Pin the exact version in the pragma and explain the choice in the README. If the version is new to the lab, add it to the `solc-select install` lines in both READMEs and in `.github/workflows/ci.yml`
- If the lesson needs more than one file, put the others in the same directory and import them from `vulnerable.sol` / `fixed.sol`
- Keep them to about 30 lines of at most about 70 characters, so they fit the code pane
- Make `vulnerable.sol` and `fixed.sol` differ only where the problem is
- Do not depend on outside libraries

### 3. Write the READMEs

Write an English `README.md` and a Japanese `README.ja.md` in the same shape as the existing lessons (for example [lessons/suicidal/README.md](lessons/suicidal/README.md)).
Right under the title, link to the other language (`English | [日本語](README.ja.md)` and so on).

1. What is dangerous, and what the fixed version changes
2. The commands to try in a regular shell
3. Caveats, such as a warning going away not proving the code is safe
4. A link to the detector's section of the Detector Documentation

Use the same link anchor as `wiki_url` in `slither --list-detectors-json`.

Then add a row for the lesson to its chapter's table in the top-level `README.md` and `README.ja.md`, using the title of the lesson's README, and update the chapter's step and detector counts and the totals.

If you can only write one of the two languages, say so in the pull request and a maintainer will help with the other.

### 4. Add the steps to catalog.json

Add two steps at the end of the lesson's chapter, one for the vulnerable version and one for the fixed version.

```json
{
  "id": "<detector>-vulnerable",
  "chapter": "high",
  "title": { "en": "Short title", "ja": "短い見出し" },
  "instruction": {
    "en": "What to look at, in one sentence.",
    "ja": "何を調べるかを 1 文で。"
  },
  "target": "lessons/<detector>/vulnerable.sol",
  "solc": "0.8.20",
  "sample": null,
  "explanation": {
    "en": "Which part of the warning to read, in one or two sentences.",
    "ja": "警告のどこを読めばよいかを 1〜2 文で。"
  },
  "detector": "<detector>",
  "expected": "finding"
}
```

| Field | Meaning |
| --- | --- |
| `id` | A unique name. Progress is saved under it, so never change it once published |
| `chapter` | `basics`, `high`, `medium`, `low`, `informational` or `optimization`. Steps of a chapter sit together, in this order |
| `title` | The title at the top of the screen (`en` and `ja`) |
| `instruction` | What the lesson is about (`en` and `ja`) |
| `target` | The file to analyze. Commands run in its directory |
| `solc` | The solc version used automatically. Match the file's pragma |
| `sample` | A sample command, shown in the tutorial steps of Basics. `null` elsewhere |
| `explanation` | How to read the output, shown under "Reading" (`en` and `ja`) |
| `detector` | The detector the step is graded on |
| `expected` | `finding` (at least one warning) or `clean` (none) |

### 5. Check it

Check that every step clears as expected:

```sh
./lab check
```

Every line should start with `✔`.
At the end, it also compares the lessons with `slither --list-detectors` and fails if a detector has no lesson or a lesson uses a detector Slither does not list.
Then open `./lab --lang en` and `./lab --lang ja` and solve your lesson for real.
Check that the code pane marks the lines the warning points at, and that the text fits the screen in both languages.

## Adding a challenge

A challenge is one contract with several bugs and no hints, and takes two steps in `catalog.json`.
On the find step the learner names the detectors that report; on the fix step they edit a copy until those findings are gone.

```text
challenges/<level>-<n>/
├── README.md       English: the story, how it works and hints, never the answers
├── README.ja.md    Japanese
└── <Name>.sol
challenges/solutions/<level>-<n>/<Name>.sol   the model fix, with a note on each finding
```

- Plant bugs whose detectors have a lesson, so that every finding can be fixed the way a lesson shows
- Check with `slither <Name>.sol` that the findings of the challenge's impact are exactly the ones you planted. Findings of lower levels may stay, but a challenge must not show findings of a higher level than its own
- The solution keeps every function of the contract and fixes the findings instead of removing code

The two steps share `target`, `solc`, `sample` and `impact`, and add these fields:

| Field | Meaning |
| --- | --- |
| `chapter` | `challenge` |
| `detector` | `null` |
| `impact` | The levels the challenge is about, such as `["High"]`. The final one has `["High", "Medium", "Low"]` |
| `expected` | `answer` for the find step, `fix` for the fix step |
| `answer` | Find step: the detectors of `impact` that report on the target, sorted |
| `keep` | Fix step: the functions the fix must keep |
| `solution` | Fix step: the path of the model solution |

Add a row for the challenge to the Challenge table in both top-level READMEs, without its detectors.
`./lab check` runs Slither on the contract and compares the findings with `answer`. It also runs Slither on the solution, which must clear the fix step and keep the functions in `keep`.

## Moving to a newer Slither

1. Install the new `slither-analyzer` and raise its version in `.github/workflows/ci.yml`, the table above and the README
2. Run `./lab check`
3. Fix the steps that no longer clear, then add lessons for the detectors listed under "No lesson for", and rename the ones listed under "Not in slither --list-detectors"
4. Update the detector count in the READMEs, and add the new lessons to their chapter tables

## Changing the code

Before opening a pull request, make sure these pass:

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

Text shown on screen is written in both languages as `t!("English", "日本語")`.
For formatted text, write `t!(format!(..), format!(..))`.

The main files:

| File | Role |
| --- | --- |
| `src/main.rs` | Screen state, key handling and built-in commands |
| `src/ui.rs` | Drawing the screen |
| `src/shell.rs` | Line editing and Tab completion at the prompt |
| `src/scan.rs` | Running Slither and solc |
| `src/grade.rs` | Deciding whether a step is cleared |
| `src/output.rs` | Output colors, wrapping and table reflow |
| `src/code.rs` | Solidity highlighting and the lines a warning points at |
| `src/docs.rs` | `help <detector>` |
| `src/check.rs` | `./lab check` |
| `src/i18n.rs` | Choosing the language, and `t!` |

## Pull requests

- Change one thing per pull request
- Describe what you changed and how you checked it
- If the screen changes, a screenshot helps

## License

Your contributions are published under the same [GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only) as this repository.
It is the same license as Slither.
