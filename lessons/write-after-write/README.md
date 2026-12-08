# write-after-write: Writing the same variable twice

English | [日本語](README.ja.md)

`setFees` should set `buyFee` and `sellFee`, but a copy-and-paste slip writes `buyFee` twice.
`buyFee` ends up with the sell fee, and `sellFee` stays zero, so selling is free.
`fixed.sol` writes the second value to `sellFee`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/write-after-write/vulnerable.sol --detect write-after-write
slither lessons/write-after-write/fixed.sol --detect write-after-write
```

When a value is overwritten before anyone reads it, the first write is useless. Usually one of the two lines has the wrong name.

See also: [Write after write](https://github.com/crytic/slither/wiki/Detector-Documentation#write-after-write)
