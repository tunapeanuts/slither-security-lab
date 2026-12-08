# array-by-reference: Clearing a copy

English | [日本語](README.ja.md)

`reset()` passes `scores` to `clear`, which takes a `memory` array.
A storage array passed to a `memory` parameter is copied, so `clear` zeroes the copy and the stored scores stay as they were.
`fixed.sol` declares the parameter as `storage`, so `clear` works on the stored array.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/array-by-reference/vulnerable.sol --detect array-by-reference
slither lessons/array-by-reference/fixed.sol --detect array-by-reference
```

Nothing fails and nothing warns. The function just does nothing, which is easy to miss in a test that only checks it does not revert.

See also: [Modifying storage array by value](https://github.com/crytic/slither/wiki/Detector-Documentation#modifying-storage-array-by-value)
