# return-bomb: Too much data in return

English | [日本語](README.ja.md)

`relay` calls any `target` with a gas limit of 100,000, so the target cannot use up the relayer's gas.
But Solidity copies whatever the target returns into memory, and that copy is paid for with the relayer's own gas, outside the limit. A target that returns a huge amount of data makes the copy so expensive that `relay` runs out of gas and reverts.
`fixed.sol` makes the call in assembly with no space for return data, so nothing is copied.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/return-bomb/vulnerable.sol --detect return-bomb
slither lessons/return-bomb/fixed.sol --detect return-bomb
```

Even `(bool success, ) = target.call(...)`, which ignores the data, still copies it. Libraries such as ExcessivelySafeCall use the same assembly approach.

See also: [Return Bomb](https://github.com/crytic/slither/wiki/Detector-Documentation#return-bomb)
