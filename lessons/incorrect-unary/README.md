# incorrect-unary: =+ instead of +=

English | [日本語](README.ja.md)

`addPoints` was meant to add `amount`, but it says `=+`. Solidity reads it as `= +amount`: assign plus `amount`.
Instead of adding to the points, each call replaces them with `amount`.
`fixed.sol` uses `+=`.

This lesson needs solc 0.4.26 (`solc-select install 0.4.26`).
From the repository root, run `export SOLC_VERSION=0.4.26` once, then try:

```sh
slither lessons/incorrect-unary/vulnerable.sol --detect incorrect-unary
slither lessons/incorrect-unary/fixed.sol --detect incorrect-unary
```

From solc 0.5.0 the unary `+` is an error, so this typo can no longer compile. This lesson uses solc 0.4.26.

See also: [Dangerous unary expressions](https://github.com/crytic/slither/wiki/Detector-Documentation#dangerous-unary-expressions)
