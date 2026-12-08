# uninitialized-storage: A pointer into slot 0

English | [日本語](README.ja.md)

In solc 0.4, a local struct declared without `memory` is a storage pointer, and when it is not initialized it points at slot 0.
`register` writes `record.name` there and overwrites `unlocked`, so any `name` whose last byte is not zero unlocks the contract.
`fixed.sol` declares `record` as `memory`.

This lesson needs solc 0.4.26 (`solc-select install 0.4.26`).
From the repository root, run `export SOLC_VERSION=0.4.26` once, then try:

```sh
slither lessons/uninitialized-storage/vulnerable.sol --detect uninitialized-storage
slither lessons/uninitialized-storage/fixed.sol --detect uninitialized-storage
```

Since solc 0.5.0, an uninitialized storage pointer is a compile error, so this lesson uses solc 0.4.26.

See also: [Uninitialized storage variables](https://github.com/crytic/slither/wiki/Detector-Documentation#uninitialized-storage-variables)
