# Security Policy

English | [日本語](SECURITY.ja.md)

## The lesson contracts are vulnerable on purpose

Every `vulnerable.sol` under `lessons/` contains a flaw so that Slither can find it, and some `fixed.sol` files fix only the one problem their lesson is about.
These are teaching material: do not report them as vulnerabilities, and do not deploy or copy them into real contracts.
If a lesson teaches something wrong, such as a fix that is still unsafe, open an ordinary issue.

## Reporting a vulnerability in the lab

Report problems in the lab itself privately, for example:

- The lab runs a program other than `slither` or `solc`, or a shell
- A lesson or `catalog.json` can make the lab read or write files outside the repository
- Output shown in the lab can control your terminal after the lab exits

Use [GitHub's private vulnerability reporting](https://github.com/tunapeanuts/slither-security-lab/security/advisories/new).
If you cannot use it, email **[tun4pe4nuts@gmail.com](mailto:tun4pe4nuts@gmail.com)**.
Do not open a public issue until a fix is released.
English or Japanese is fine.

Please include the version (`git describe --tags`), the steps to reproduce and what an attacker gains.
We aim to reply within a week.

Problems in Slither, solc or solc-select go to their own projects: [Slither](https://github.com/crytic/slither/security), [Solidity](https://github.com/ethereum/solidity/security/policy), [solc-select](https://github.com/crytic/solc-select).

## Supported versions

Only the latest release gets fixes.
