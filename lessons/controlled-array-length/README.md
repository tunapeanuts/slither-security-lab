# controlled-array-length: Setting an array's length

English | [日本語](README.ja.md)

Before solc 0.6.0, a dynamic array's `length` could be assigned.
`resize` lets anyone set it to `2**256 - 1`, after which `set` can write at any index. Elements are stored at positions derived from a hash, and with that length every storage slot of the contract is in reach, `owner` included.
`fixed.sol` keeps the items in a mapping with a counter, so no caller sets a length.

This lesson needs solc 0.5.17 (`solc-select install 0.5.17`).
From the repository root, run `export SOLC_VERSION=0.5.17` once, then try:

```sh
slither lessons/controlled-array-length/vulnerable.sol --detect controlled-array-length
slither lessons/controlled-array-length/fixed.sol --detect controlled-array-length
```

In solc 0.5 code, Slither also reports `push` and `pop`, so `fixed.sol` avoids dynamic arrays altogether.

See also: [Tainted array length assignment](https://github.com/crytic/slither/wiki/Detector-Documentation#array-length-assignment)
