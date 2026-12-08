# Changelog

English | [日本語](CHANGELOG.ja.md)

## 1.0.0 - 2026-12-08

The first release.
The lessons cover 100 of the 101 detectors that `slither --list-detectors` shows in Slither 0.11.6, in 202 steps.

| Chapter | Steps | Detectors |
| --- | --- | --- |
| Basics | 22 | 10, with a 4-step tutorial |
| High | 46 | 23 |
| Medium | 48 | 24 |
| Low | 34 | 17 |
| Informational | 42 | 21 |
| Optimization | 10 | 5 |

`name-reused` is not covered: Slither only runs it on Truffle projects.

- A terminal pane that works like your shell, with the lesson and the code on the same screen
- Grading by detector and target file: a vulnerable contract clears with at least one warning, its fixed version with none
- The lines a warning points at are marked in the code
- `help DETECTOR` shows the documentation built into the installed Slither
- A page for each cleared chapter and an all-clear page, brought back with `trophy`
- English and Japanese, chosen from `LANG` or with `--lang`
- `./lab check` runs every step and fails when a detector Slither lists has no lesson
- A security policy (SECURITY.md) and CI that also tests the oldest supported Rust, 1.88
