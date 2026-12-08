# storage-array: A compiler bug with negative numbers

English | [日本語](README.ja.md)

solc 0.4.7 to 0.5.9 had a bug: assigning an array of signed integers to a storage array of a different type could corrupt the stored values.
`reset()` writes `[-1, -1, -1]` (an `int8` array) into `deltas` (an `int256` array), and an affected compiler may store something other than -1.
The code itself is fine. `fixed.sol` is the same contract for solc 0.5.17, where the bug is fixed.

This lesson needs solc 0.5.9 and 0.5.17 (`solc-select install 0.5.9 0.5.17`).
From the repository root, give each file its own compiler:

```sh
SOLC_VERSION=0.5.9 slither lessons/storage-array/vulnerable.sol --detect storage-array
SOLC_VERSION=0.5.17 slither lessons/storage-array/fixed.sol --detect storage-array
```

Slither reports this only for affected compilers. Pin the pragma to a version without known bugs, such as `pragma solidity 0.5.17;` rather than `^0.5.0`.

See also: [Signed storage integer array compiler bug](https://github.com/crytic/slither/wiki/Detector-Documentation#storage-signed-integer-array)
