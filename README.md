# Slither Security Lab

English | [日本語](README.ja.md)

[![CI](https://github.com/tunapeanuts/slither-security-lab/actions/workflows/ci.yml/badge.svg)](https://github.com/tunapeanuts/slither-security-lab/actions/workflows/ci.yml)

<p align="center">
  <img src="docs/images/opening.gif" width="720" alt="The Slither Security Lab opening screen. The SLITHER and SECURITY LAB logos sweep in from the left, followed by your progress in each chapter and the installed slither version">
</p>

A terminal lab for learning [Slither](https://github.com/crytic/slither) by typing its commands yourself and reading what comes back.
Built with Ratatui, it puts the lesson, the code and a terminal that works like your shell on one screen.
The lessons are grouped into chapters.
Basics teaches you how to use the lab and read a finding. After that comes one chapter per impact level, from High down to Optimization.
In each lesson you analyze a vulnerable contract and its fixed version and compare the results.
The lessons cover 100 of the 101 detectors that `slither --list-detectors` shows in Slither 0.11.6, in 202 steps.

| Chapter | Steps | Detectors |
| --- | --- | --- |
| Basics | 22 | 10 detectors, starting with `tx-origin`. The first 4 steps are a tutorial |
| High | 46 | The other 23 detectors that Slither rates High impact |
| Medium | 48 | The other 24 detectors that Slither rates Medium impact |
| Low | 34 | The 17 detectors that Slither rates Low impact |
| Informational | 42 | The 21 detectors that Slither rates Informational |
| Optimization | 10 | The 5 detectors that Slither rates Optimization |

Basics:

| Lesson | Detector | Impact | What goes wrong |
| --- | --- | --- | --- |
| 1 | `tx-origin` | Medium | Authorization with `tx.origin` |
| 2 | `unchecked-lowlevel` | Medium | The return value of a low-level `call` is ignored |
| 3 | `reentrancy-eth` | High | The balance is updated after sending Ether |
| 4 | `controlled-delegatecall` | High | The caller chooses the `delegatecall` target |
| 5 | `arbitrary-send-eth` | High | The caller chooses where Ether goes |
| 6 | `suicidal` | High | Anyone can `selfdestruct` the contract |
| 7 | `unchecked-transfer` | High | The return value of a token transfer is ignored |
| 8 | `weak-prng` | High | A draw based on `block.timestamp` |
| 9 | `incorrect-equality` | Medium | A balance compared with `==` |
| 10 | `locked-ether` | Medium | Ether that can never be withdrawn |

High: `arbitrary-send-erc20`, `arbitrary-send-erc20-permit`, `msg-value-loop`, `delegatecall-loop`, `msg-value-in-nonpayable`, `reentrancy-balance`, `unprotected-upgrade`, `protected-vars`, `uninitialized-state`, `array-by-reference`, `encode-packed-collision`, `incorrect-exp`, `incorrect-shift`, `incorrect-return`, `return-leave`, `rtlo`, `shadowing-state`, `controlled-array-length`, `uninitialized-storage`, `public-mappings-nested`, `multiple-constructors`, `storage-array`, `abiencoderv2-array`.

Medium: `reentrancy-no-eth`, `unchecked-send`, `unused-return`, `uninitialized-local`, `divide-before-multiply`, `tautology`, `tautological-compare`, `boolean-cst`, `write-after-write`, `mapping-deletion`, `erc20-interface`, `erc721-interface`, `domain-separator-collision`, `out-of-order-retryable`, `gelato-unprotected-randomness`, `chronicle-unchecked-price`, `pyth-deprecated-functions`, `pyth-unchecked-confidence`, `pyth-unchecked-publishtime`, `shadowing-abstract`, `constant-function-state`, `constant-function-asm`, `reused-constructor`, `enum-conversion`.

Low: `missing-zero-check`, `events-access`, `events-maths`, `timestamp`, `calls-loop`, `reentrancy-benign`, `reentrancy-events`, `return-bomb`, `shadowing-local`, `shadowing-builtin`, `incorrect-modifier`, `void-cst`, `chainlink-feed-registry`, `optimism-deprecation`, `incorrect-unary`, `variable-scope`, `uninitialized-fptr-cst`.

Informational: `reentrancy-unlimited-gas`, `dead-code`, `unused-state`, `redundant-statements`, `boolean-equal`, `too-many-digits`, `unindexed-event-address`, `erc20-indexed`, `naming-convention`, `costly-loop`, `function-init-state`, `assert-state-change`, `low-level-calls`, `assembly`, `missing-inheritance`, `unimplemented-functions`, `incorrect-using-for`, `cyclomatic-complexity`, `solc-version`, `pragma`, `deprecated-standards`.

Optimization: `constable-states`, `immutable-states`, `cache-array-length`, `external-function`, `var-read-using-this`.

`name-reused` is not covered: Slither only runs it on Truffle projects, and Truffle has been discontinued.

Clearing a chapter opens a page for it, and clearing every step opens the all-clear page. `trophy` brings them back later.

## Setup

You need Rust 1.88 or later, Python 3.10 or later, Slither 0.11 or later, and `solc-select`.

```sh
python3 -m pip install --user -U slither-analyzer solc-select
solc-select install 0.8.20 0.8.24 0.5.17 0.5.9 0.4.26 0.4.22 0.4.4
slither --version
```

If `slither` is not found, add `~/.local/bin` to your `PATH`.
Older versions of Slither name some detectors differently, so some steps may not clear. If the opening screen shows a warning, update with the `-U` command above.
Most lessons use solc 0.8.20. The other versions are for lessons about a particular compiler: bugs in old versions, code that newer versions reject, and the version check itself.
You do not need `solc-select use` to switch your global compiler.

## Run

```sh
git clone https://github.com/tunapeanuts/slither-security-lab.git
cd slither-security-lab
./lab
```

The first run builds the TUI with Cargo.
The opening screen shows your progress and checks `slither --version`. Press Enter to pick up where you left off.
Use a terminal of at least 60 columns × 16 rows. From 100 columns on, the code and the terminal sit side by side.

The language follows `LANG` (or `LC_ALL` / `LC_MESSAGES` when set): Japanese when it starts with `ja`, English otherwise.
To choose regardless of `LANG`, pass `--lang`.

```sh
./lab --lang ja
```

![Step 7 of Basics, "Look for reentrancy". On the left, the code of vulnerable.sol with the lines the warning points at; on the right, the output of slither vulnerable.sol --detect reentrancy-eth and the cleared message](docs/images/lab.png)

From top to bottom: the step title and your progress, the lesson and what clears it, the code and the terminal, and a status bar.
Use the terminal as you would your shell. Type a command after `$` and press Enter; the output scrolls by, and a new `$` appears when it is done.
Commands run in the current lesson's directory, so a file name is enough: `slither vulnerable.sol --detect tx-origin`.
The Solidity compiler version is set for each lesson too, and shown at the top right of the terminal pane.
Slither's colors are kept, and the `--list-detectors` table is reflowed to fit the screen.

A vulnerable example clears with at least one warning from the given detector, and its fixed version clears with none.
The target file and detector are checked as well, so analyzing a different file does not count.
When you clear a step you see `✔ Cleared`; type `next` to move on.
Wondering what tx-origin is? Type `help tx-origin` for the description, an exploit scenario with code, the recommendation and the wiki link.
This text comes from the documentation built into your installed Slither (`slither --list-detectors-json`), so it works offline and always matches your version.
The lines a warning points at are marked in the code on the left: `●` is the statement at fault, `│` is the extent of its function.
Your progress is saved in `.slither-lab-state.json`, and the lab reopens at the first step you have not cleared.

### Commands

| Command | What it does |
| --- | --- |
| `slither …` / `solc …` | Run it. `SOLC_VERSION=… slither …` tries another compiler |
| `next` / `prev` | Next / previous step |
| `steps` / `step N` | List the steps of this chapter / go to its step N |
| `chapter [NAME]` | List the chapters / go to one (`basics`, `high`, …) |
| `ls` / `cat FILE` | List files / print a file |
| `less [FILE]` | Read the code full screen (also `F2`) |
| `clear` | Clear the screen (`Ctrl+L`) |
| `trophy [NAME]` | Open the page of a cleared chapter, or the all-clear page |
| `help` | List commands and keys |
| `help DETECTOR` / `man DETECTOR` | The official documentation of a detector, as on the Slither wiki. Part of a name is enough |
| `exit` | Quit (`Ctrl+D` on an empty line) |

### Keys

The prompt uses the same keys as readline in bash and other shells.

| Key | What it does |
| --- | --- |
| `Tab` | Complete commands, file names, `--` options, and detector names after `--detect` or `help`. Lists the candidates when there are several |
| `↑` / `↓`, `Ctrl+P` / `Ctrl+N` | History |
| `←` / `→`, `Ctrl+B` / `Ctrl+F` | Move the cursor |
| `Ctrl+←` / `Ctrl+→`, `Alt+B` / `Alt+F` | Move by word |
| `Home` / `End`, `Ctrl+A` / `Ctrl+E` | Start / end of line |
| `Ctrl+U` / `Ctrl+K` / `Ctrl+W` | Delete before the cursor / after it / the previous word |
| `Ctrl+C` | Discard the line, or stop the running command |
| `Ctrl+D` | Quit on an empty line |
| `Ctrl+L` | Clear the screen |
| `PageUp` / `PageDown`, `Shift+↑` / `Shift+↓`, mouse wheel | Scroll back through the output. Typing jumps back to the bottom |
| `F2` | Read the code full screen |

`Esc` does not quit.
The lab uses the mouse wheel, so hold `Shift` while dragging to select and copy text.
In the VS Code integrated terminal, VS Code takes `F1` and `Ctrl+P` for itself; use `help` and `↑` instead.

The full-screen code view uses the same keys as less.

| Key | What it does |
| --- | --- |
| `j` / `k`, `↑` / `↓` | One line |
| `Space` / `b`, `PageDown` / `PageUp` | One page |
| `g` / `G` | Top / end |
| `h` / `l`, `←` / `→` | Sideways |
| `n` / `N` | Next / previous line a warning points at |
| `Tab` | Switch between `vulnerable.sol` and `fixed.sol` |
| `q`, `Esc`, `F2` | Back |

Only `slither` and `solc` run as external commands, and pipes and redirections are not supported.
A command that runs longer than 180 seconds is stopped.
Slither may exit with `1` when it finds something, so read the warnings and the result count rather than the exit code.

To try the lessons in a regular shell instead, follow each lesson's README: it gives the compiler version and the commands.

## Contributing

New lessons, better explanations and bug reports are all welcome.
[CONTRIBUTING.md](CONTRIBUTING.md) explains how to add a lesson, how to check it and how pull requests work.
Please follow the [Code of Conduct](CODE_OF_CONDUCT.md).
After adding or changing a lesson, check that every step still clears as expected:

```sh
./lab check
```

## License

Copyright (C) 2026 Slither Security Lab contributors

[GNU Affero General Public License v3.0](LICENSE) (AGPL-3.0-only), the same license as [Slither](https://github.com/crytic/slither), which this lab runs.
This program is free software: you can redistribute it and/or modify it under the terms of the AGPLv3.
It is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY. See [LICENSE](LICENSE) for details.
