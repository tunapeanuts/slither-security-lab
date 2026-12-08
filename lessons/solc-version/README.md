# solc-version: A compiler with known bugs

English | [日本語](README.ja.md)

`vulnerable.sol` pins solc 0.8.20. Slither's list of known compiler bugs has three for this version.
This contract does not trigger any of them, but each new line of code has to be checked against the list. A version with no known bugs removes that work.
`fixed.sol` is the same code with solc 0.8.24, for which Slither's list shows no known bugs.

This lesson needs solc 0.8.20 and 0.8.24 (`solc-select install 0.8.20 0.8.24`).
From the repository root, give each file its own compiler:

```sh
SOLC_VERSION=0.8.20 slither lessons/solc-version/vulnerable.sol --detect solc-version
SOLC_VERSION=0.8.24 slither lessons/solc-version/fixed.sol --detect solc-version
```

Every other 0.8.20 lesson in this lab would also get this result. Slither's list of known bugs is the one bundled with Slither 0.11.6, and newer bugs may be missing from it.

See also: [Incorrect versions of Solidity](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-versions-of-solidity)
