# Slither Security Lab

English | [日本語](README.ja.md)

[![CI](https://github.com/tunapeanuts/slither-security-lab/actions/workflows/ci.yml/badge.svg)](https://github.com/tunapeanuts/slither-security-lab/actions/workflows/ci.yml) [![Latest release](https://img.shields.io/github/v/release/tunapeanuts/slither-security-lab)](https://github.com/tunapeanuts/slither-security-lab/releases/latest)

**Learn Slither hands-on, right in your terminal!**

Slither Security Lab is a terminal lab for [Slither](https://github.com/crytic/slither), the static analyzer for smart contracts.
You type the commands yourself, read what Slither reports, and compare a vulnerable contract with its fixed version.
Lesson by lesson, you find out what each detector catches and why it matters.

<p align="center">
  <img src="docs/images/opening.gif" width="720" alt="The Slither Security Lab opening screen. The SLITHER and SECURITY LAB logos sweep in from the left, followed by your progress in each chapter and the installed slither version">
</p>

Everything sits on one screen, built with Ratatui: the lesson, the code, and a terminal that works just like your shell.
Start with Basics to learn the lab and how to read a finding.
Then work your way through one chapter per impact level, from High down to Optimization.
In 202 steps you meet 100 of the 101 detectors in Slither 0.11.6, one at a time.
Then put them to the test in the Challenge chapter: find the bugs in a contract with no hints, and fix them yourself.
Clear a chapter and a celebration page pops up. Can you clear them all?

Open a chapter to see the detectors it covers.

<details>
<summary><b>Basics · 22 steps · 10 detectors</b></summary>

The first 4 steps are a tutorial on using the lab. The 10 lessons after them each take one detector, from several impact levels.

| Lesson | Detector | Impact | What goes wrong |
| --- | --- | --- | --- |
| 1 | [`tx-origin`](lessons/tx-origin/) | Medium | Authorization with `tx.origin` |
| 2 | [`unchecked-lowlevel`](lessons/unchecked-lowlevel/) | Medium | The return value of a low-level `call` is ignored |
| 3 | [`reentrancy-eth`](lessons/reentrancy-eth/) | High | The balance is updated after sending Ether |
| 4 | [`controlled-delegatecall`](lessons/controlled-delegatecall/) | High | The caller chooses the `delegatecall` target |
| 5 | [`arbitrary-send-eth`](lessons/arbitrary-send-eth/) | High | The caller chooses where Ether goes |
| 6 | [`suicidal`](lessons/suicidal/) | High | Anyone can `selfdestruct` the contract |
| 7 | [`unchecked-transfer`](lessons/unchecked-transfer/) | High | The return value of a token transfer is ignored |
| 8 | [`weak-prng`](lessons/weak-prng/) | High | A draw based on `block.timestamp` |
| 9 | [`incorrect-equality`](lessons/incorrect-equality/) | Medium | A balance compared with `==` |
| 10 | [`locked-ether`](lessons/locked-ether/) | Medium | Ether that can never be withdrawn |

</details>

<details>
<summary><b>High · 46 steps · 23 detectors</b></summary>

The detectors Slither rates High impact that Basics does not cover.

| Detector | Lesson |
| --- | --- |
| [`arbitrary-send-erc20`](lessons/arbitrary-send-erc20/) | Pulling tokens from someone else |
| [`arbitrary-send-erc20-permit`](lessons/arbitrary-send-erc20-permit/) | Trusting permit too much |
| [`msg-value-loop`](lessons/msg-value-loop/) | Counting msg.value again and again |
| [`delegatecall-loop`](lessons/delegatecall-loop/) | Reusing msg.value with multicall |
| [`msg-value-in-nonpayable`](lessons/msg-value-in-nonpayable/) | A fee nobody can pay |
| [`reentrancy-balance`](lessons/reentrancy-balance/) | Paying once, buying twice |
| [`unprotected-upgrade`](lessons/unprotected-upgrade/) | An implementation anyone can take over |
| [`protected-vars`](lessons/protected-vars/) | Telling Slither who may write |
| [`uninitialized-state`](lessons/uninitialized-state/) | A treasury that was never set |
| [`array-by-reference`](lessons/array-by-reference/) | Clearing a copy |
| [`encode-packed-collision`](lessons/encode-packed-collision/) | Two names, one hash |
| [`incorrect-exp`](lessons/incorrect-exp/) | ^ is not a power |
| [`incorrect-shift`](lessons/incorrect-shift/) | Shifting the wrong way round |
| [`incorrect-return`](lessons/incorrect-return/) | A return that ends everything |
| [`return-leave`](lessons/return-leave/) | Returning two values the wrong way |
| [`rtlo`](lessons/rtlo/) | Code that reads backwards |
| [`shadowing-state`](lessons/shadowing-state/) | Two owners |
| [`controlled-array-length`](lessons/controlled-array-length/) | Setting an array's length |
| [`uninitialized-storage`](lessons/uninitialized-storage/) | A pointer into slot 0 |
| [`public-mappings-nested`](lessons/public-mappings-nested/) | A getter you can't trust |
| [`multiple-constructors`](lessons/multiple-constructors/) | Two constructors |
| [`storage-array`](lessons/storage-array/) | A compiler bug with negative numbers |
| [`abiencoderv2-array`](lessons/abiencoderv2-array/) | Encoding nested arrays wrongly |

</details>

<details>
<summary><b>Medium · 48 steps · 24 detectors</b></summary>

The detectors Slither rates Medium impact that Basics does not cover.

| Detector | Lesson |
| --- | --- |
| [`reentrancy-no-eth`](lessons/reentrancy-no-eth/) | Reentrancy without Ether |
| [`unchecked-send`](lessons/unchecked-send/) | A refund that can vanish |
| [`unused-return`](lessons/unused-return/) | Not looking at the result |
| [`uninitialized-local`](lessons/uninitialized-local/) | A local that stays zero |
| [`divide-before-multiply`](lessons/divide-before-multiply/) | Dividing too early |
| [`tautology`](lessons/tautology/) | A check that always passes |
| [`tautological-compare`](lessons/tautological-compare/) | Comparing a value with itself |
| [`boolean-cst`](lessons/boolean-cst/) | \|\| true |
| [`write-after-write`](lessons/write-after-write/) | Writing the same variable twice |
| [`mapping-deletion`](lessons/mapping-deletion/) | delete does not empty a mapping |
| [`erc20-interface`](lessons/erc20-interface/) | A transfer that returns nothing |
| [`erc721-interface`](lessons/erc721-interface/) | An NFT that looks like ERC-20 |
| [`domain-separator-collision`](lessons/domain-separator-collision/) | A name that hides DOMAIN_SEPARATOR |
| [`out-of-order-retryable`](lessons/out-of-order-retryable/) | Two messages to L2 |
| [`gelato-unprotected-randomness`](lessons/gelato-unprotected-randomness/) | Drawing again and again |
| [`chronicle-unchecked-price`](lessons/chronicle-unchecked-price/) | Trusting the oracle blindly |
| [`pyth-deprecated-functions`](lessons/pyth-deprecated-functions/) | A deprecated Pyth function |
| [`pyth-unchecked-confidence`](lessons/pyth-unchecked-confidence/) | Ignoring how sure the price is |
| [`pyth-unchecked-publishtime`](lessons/pyth-unchecked-publishtime/) | A price from long ago |
| [`shadowing-abstract`](lessons/shadowing-abstract/) | Two admins |
| [`constant-function-state`](lessons/constant-function-state/) | A view that writes |
| [`constant-function-asm`](lessons/constant-function-asm/) | Assembly in a view |
| [`reused-constructor`](lessons/reused-constructor/) | Arguments given twice |
| [`enum-conversion`](lessons/enum-conversion/) | An enum value that does not exist |

</details>

<details>
<summary><b>Low · 34 steps · 17 detectors</b></summary>

| Detector | Lesson |
| --- | --- |
| [`missing-zero-check`](lessons/missing-zero-check/) | Handing the vault to nobody |
| [`events-access`](lessons/events-access/) | A silent change of owner |
| [`events-maths`](lessons/events-maths/) | A silent change of fee |
| [`timestamp`](lessons/timestamp/) | A 30-second window |
| [`calls-loop`](lessons/calls-loop/) | One failure stops everyone |
| [`reentrancy-benign`](lessons/reentrancy-benign/) | A counter updated too late |
| [`reentrancy-events`](lessons/reentrancy-events/) | Events in the wrong order |
| [`return-bomb`](lessons/return-bomb/) | Too much data in return |
| [`shadowing-local`](lessons/shadowing-local/) | owner = owner |
| [`shadowing-builtin`](lessons/shadowing-builtin/) | A require that does not stop |
| [`incorrect-modifier`](lessons/incorrect-modifier/) | A modifier that skips silently |
| [`void-cst`](lessons/void-cst/) | Calling a constructor that does not exist |
| [`chainlink-feed-registry`](lessons/chainlink-feed-registry/) | A registry only on mainnet |
| [`optimism-deprecation`](lessons/optimism-deprecation/) | A retired Optimism contract |
| [`incorrect-unary`](lessons/incorrect-unary/) | =+ instead of += |
| [`variable-scope`](lessons/variable-scope/) | A variable used outside its block |
| [`uninitialized-fptr-cst`](lessons/uninitialized-fptr-cst/) | Calling a function pointer too early |

</details>

<details>
<summary><b>Informational · 42 steps · 21 detectors</b></summary>

| Detector | Lesson |
| --- | --- |
| [`reentrancy-unlimited-gas`](lessons/reentrancy-unlimited-gas/) | Safe only thanks to 2300 gas |
| [`dead-code`](lessons/dead-code/) | A check nobody calls |
| [`unused-state`](lessons/unused-state/) | A limit that limits nothing |
| [`redundant-statements`](lessons/redundant-statements/) | deadline; |
| [`boolean-equal`](lessons/boolean-equal/) | == false |
| [`too-many-digits`](lessons/too-many-digits/) | Counting zeros |
| [`unindexed-event-address`](lessons/unindexed-event-address/) | An event you cannot search |
| [`erc20-indexed`](lessons/erc20-indexed/) | A Transfer event without indexes |
| [`naming-convention`](lessons/naming-convention/) | Mint or mint? |
| [`costly-loop`](lessons/costly-loop/) | Writing storage in a loop |
| [`function-init-state`](lessons/function-init-state/) | A fee computed too early |
| [`assert-state-change`](lessons/assert-state-change/) | An assert that counts |
| [`low-level-calls`](lessons/low-level-calls/) | Calling a token by hand |
| [`assembly`](lessons/assembly/) | Assembly you do not need |
| [`missing-inheritance`](lessons/missing-inheritance/) | Implements, but does not say so |
| [`unimplemented-functions`](lessons/unimplemented-functions/) | abstract to make the error go away |
| [`incorrect-using-for`](lessons/incorrect-using-for/) | A using that attaches nothing |
| [`cyclomatic-complexity`](lessons/cyclomatic-complexity/) | Too many branches |
| [`solc-version`](lessons/solc-version/) | A compiler with known bugs |
| [`pragma`](lessons/pragma/) | Two files, two versions |
| [`deprecated-standards`](lessons/deprecated-standards/) | throw and suicide |

</details>

<details>
<summary><b>Optimization · 10 steps · 5 detectors</b></summary>

| Detector | Lesson |
| --- | --- |
| [`constable-states`](lessons/constable-states/) | A price that never changes |
| [`immutable-states`](lessons/immutable-states/) | An owner set once |
| [`cache-array-length`](lessons/cache-array-length/) | Reading length on every lap |
| [`external-function`](lessons/external-function/) | public where external would do |
| [`var-read-using-this`](lessons/var-read-using-this/) | Calling yourself to read a variable |

</details>

<details>
<summary><b>Challenge · 14 steps · 7 problems</b></summary>

Each problem is a contract with several bugs in it, and nothing tells you which detectors find them.
First name every detector of the problem's impact that reports on it. Then fix your own copy until Slither reports none of them.

| Problem | Contract | Impact | What it does |
| --- | --- | --- | --- |
| High 1 | [`Crowdfund.sol`](challenges/high-1/) | High | Pledges that the creator claims or the backers take back |
| High 2 | [`Raffle.sol`](challenges/high-2/) | High | A raffle whose winner takes the pot |
| Medium 1 | [`Payroll.sol`](challenges/medium-1/) | Medium | Pay for the days worked |
| Medium 2 | [`Market.sol`](challenges/medium-2/) | Medium | A private market that keeps a fee |
| Low 1 | [`Treasury.sol`](challenges/low-1/) | Low | An admin who sets the fee and who collects it |
| Low 2 | [`Airdrop.sol`](challenges/low-2/) | Low | The same tokens for everyone who registered |
| Final | [`Vault.sol`](challenges/final/) | High, Medium, Low | A vault whose keeper puts the tokens to work |

The detectors are left out here on purpose.
Model solutions with notes are in [challenges/solutions](challenges/solutions/), and `solution` opens them in the lab once you clear a fix step.
Clearing High, Medium or Low points you to its problems.

</details>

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

`main` may include changes that are not released yet. Each release and what changed in it are listed on [Releases](https://github.com/tunapeanuts/slither-security-lab/releases) and in [CHANGELOG.md](CHANGELOG.md).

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
| `steps [NAME]` | List the steps of this chapter, or of another one |
| `step [NAME] N` | Go to step N of this chapter, or of another one (`step challenge 3`) |
| `chapter [NAME]` | List the chapters / go to one (`basics`, `high`, …) |
| `ls` / `cat FILE` | List files / print a file |
| `less [FILE]` | Read the code full screen (also `F2`) |
| `clear` | Clear the screen (`Ctrl+L`) |
| `trophy [NAME]` | Open the page of a cleared chapter, or the all-clear page |
| `help` | List commands and keys |
| `help DETECTOR` / `man DETECTOR` | The official documentation of a detector, as on the Slither wiki. Part of a name is enough |
| `exit` | Quit (`Ctrl+D` on an empty line) |

The Challenge chapter adds these.

| Command | What it does |
| --- | --- |
| `answer NAME…` | Name the detectors that report (find steps) |
| `edit` | Open your copy in `$VISUAL` or `$EDITOR` (fix steps) |
| `diff` | Show what you changed |
| `reset --yes` | Start your copy over from the original |
| `solution` | Open the model solution once the fix step clears. Tab switches between it and your copy |

![High 1 of the Challenge chapter, "find the problems". On the left, the code of Crowdfund.sol with the lines Slither points at; on the right, the output of slither Crowdfund.sol and the answer "reentrancy-eth tx-origin", which the lab rejects because tx-origin is Medium, not High, and two more High detectors report](docs/images/challenge.png)

On a fix step you edit a copy in `.slither-lab-work/`, which git ignores, so the original stays as it was.
You can also edit the copy in another window: the code pane reloads when the file changes.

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
