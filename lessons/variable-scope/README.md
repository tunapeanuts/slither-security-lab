# variable-scope: A variable used outside its block

English | [日本語](README.ja.md)

`extra` is declared inside the `if` block, but used after it.
In solc 0.4, a variable is visible in the whole function, wherever it is declared. When `bonus` is false, the declaration is never reached and `extra` is zero. The result happens to be right, but the code reads as if `extra` did not exist there, which hides real mistakes.
`fixed.sol` declares `extra` before the `if`.

This lesson needs solc 0.4.26 (`solc-select install 0.4.26`).
From the repository root, run `export SOLC_VERSION=0.4.26` once, then try:

```sh
slither lessons/variable-scope/vulnerable.sol --detect variable-scope
slither lessons/variable-scope/fixed.sol --detect variable-scope
```

From solc 0.5.0 a variable is visible only inside its block, and this code no longer compiles. This lesson uses solc 0.4.26.

See also: [Pre-declaration usage of local variables](https://github.com/crytic/slither/wiki/Detector-Documentation#pre-declaration-usage-of-local-variables)
