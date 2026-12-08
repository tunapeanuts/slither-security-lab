# tautology: A check that always passes

English | [日本語](README.ja.md)

`setPrice` checks `newPrice >= 0`, but `newPrice` is a `uint256`, which can never be negative. The check always passes.
The intent was to reject zero. With a price of zero, `buy` divides by zero and reverts, so nobody can buy anything.
`fixed.sol` checks `newPrice > 0`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/tautology/vulnerable.sol --detect tautology
slither lessons/tautology/fixed.sol --detect tautology
```

The detector also finds the opposite case: a comparison that can never be true, such as a `uint8` compared with `256`.

See also: [Tautology or contradiction](https://github.com/crytic/slither/wiki/Detector-Documentation#tautology-or-contradiction)
