# tautological-compare: Comparing a value with itself

English | [日本語](README.ja.md)

`withdraw` should wait until `unlock`, but the check reads `unlock <= unlock`. It compares the value with itself, so it is always true.
Anyone can withdraw right after depositing, and the lock does nothing.
`fixed.sol` compares `unlock` with `block.timestamp`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/tautological-compare/vulnerable.sol --detect tautological-compare
slither lessons/tautological-compare/fixed.sol --detect tautological-compare
```

This is a typo, and it compiles without a warning. A detector or a test that tries to withdraw too early catches it.

See also: [Tautological compare](https://github.com/crytic/slither/wiki/Detector-Documentation#tautological-compare)
