# constant-function-asm: Assembly in a view

English | [日本語](README.ja.md)

`latestPrice` is declared `view`, but its assembly block writes `reads` with `sstore`.
The compiler cannot check what assembly does, so solc 0.4 accepts this without complaint. From 0.5.0, `view` calls use `STATICCALL`, and the write makes them revert.
`fixed.sol` drops `view`.

This lesson needs solc 0.4.26 (`solc-select install 0.4.26`).
From the repository root, run `export SOLC_VERSION=0.4.26` once, then try:

```sh
slither lessons/constant-function-asm/vulnerable.sol --detect constant-function-asm
slither lessons/constant-function-asm/fixed.sol --detect constant-function-asm
```

With solc 0.4, Slither reports any `view` function that contains assembly, even one that only reads. It cannot tell either.

See also: [Constant functions using assembly code](https://github.com/crytic/slither/wiki/Detector-Documentation#constant-functions-using-assembly-code)
