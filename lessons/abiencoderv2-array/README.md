# abiencoderv2-array: Encoding nested arrays wrongly

English | [日本語](README.ja.md)

With `pragma experimental ABIEncoderV2`, solc 0.4.7 to 0.5.9 could encode a storage array of arrays or structs incorrectly.
`snapshot()` passes the stored `grid` to `abi.encode`, so the bytes it returns may not match what is stored.
As in the storage-array lesson, the code itself is fine. `fixed.sol` is the same contract for solc 0.5.17.

This lesson needs solc 0.5.9 and 0.5.17 (`solc-select install 0.5.9 0.5.17`).
From the repository root, give each file its own compiler:

```sh
SOLC_VERSION=0.5.9 slither lessons/abiencoderv2-array/vulnerable.sol --detect abiencoderv2-array
SOLC_VERSION=0.5.17 slither lessons/abiencoderv2-array/fixed.sol --detect abiencoderv2-array
```

The same bug affects events and external calls that take such an array. ABI coder v2 became the default in solc 0.8.0 and is no longer experimental.

See also: [Storage abiencoderv2 array](https://github.com/crytic/slither/wiki/Detector-Documentation#storage-abiencoderv2-array)
