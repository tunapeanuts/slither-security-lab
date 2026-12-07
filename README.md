# Slither Security Lab

English | [日本語](README.ja.md)

![The Slither Security Lab opening screen. The SLITHER and SECURITY LAB logos sweep in from the left, followed by your progress and the installed slither version](docs/images/opening.gif)

A terminal lab for learning [Slither](https://github.com/crytic/slither) by typing its commands yourself and reading what comes back.
Built with Ratatui, it puts the lesson, the code and a terminal that works like your shell on one screen.
There are 22 steps: the first 4 are a tutorial, and the rest are lessons with no sample command.
Across 10 detectors, you analyze a vulnerable contract and its fixed version and compare the results.

| Lesson | Detector | Impact | What goes wrong |
| --- | --- | --- | --- |
| 01 | `tx-origin` | Medium | Authorization with `tx.origin` |
| 02 | `unchecked-lowlevel` | Medium | The return value of a low-level `call` is ignored |
| 03 | `reentrancy-eth` | High | The balance is updated after sending Ether |
| 04 | `controlled-delegatecall` | High | The caller chooses the `delegatecall` target |
| 05 | `arbitrary-send-eth` | High | The caller chooses where Ether goes |
| 06 | `suicidal` | High | Anyone can `selfdestruct` the contract |
| 07 | `unchecked-transfer` | High | The return value of a token transfer is ignored |
| 08 | `weak-prng` | High | A draw based on `block.timestamp` |
| 09 | `incorrect-equality` | Medium | A balance compared with `==` |
| 10 | `locked-ether` | Medium | Ether that can never be withdrawn |

Clear every step and an all-clear page opens. You can bring it back later with `trophy`.

## Setup

You need Rust 1.88 or later, Python 3.10 or later, Slither 0.11 or later, and `solc-select`.

```sh
python3 -m pip install --user -U slither-analyzer solc-select
solc-select install 0.8.20
slither --version
```

If `slither` is not found, add `~/.local/bin` to your `PATH`.
Older versions of Slither name some detectors differently, so some steps may not clear. If the opening screen shows a warning, update with the `-U` command above.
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

![Lesson 7, "Look for reentrancy". On the left, the code of vulnerable.sol with the lines the warning points at; on the right, the output of slither vulnerable.sol --detect reentrancy-eth and the cleared message](docs/images/lab.png)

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
| `steps` / `step N` | List the steps / go to step N |
| `ls` / `cat FILE` | List files / print a file |
| `less [FILE]` | Read the code full screen (also `F2`) |
| `clear` | Clear the screen (`Ctrl+L`) |
| `trophy` | Open the all-clear page once every step is cleared |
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

To try the lessons in a regular shell instead, run `export SOLC_VERSION=0.8.20` once first. Each lesson's README walks through the commands.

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
