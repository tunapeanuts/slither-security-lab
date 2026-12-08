# unused-return: Not looking at the result

English | [日本語](README.ja.md)

`sell` asks `pool` to swap and ignores `amountOut`, the amount the seller actually received.
If the price moves just before the swap, for example because someone trades in front of it on purpose, the seller gets far less and the contract does not notice.
`fixed.sol` reads `amountOut` and reverts when it is below the `minOut` the seller asked for.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/unused-return/vulnerable.sol --detect unused-return
slither lessons/unused-return/fixed.sol --detect unused-return
```

When a function returns a value, it is usually something the caller needs to check. Ignoring it is rarely right.

See also: [Unused return](https://github.com/crytic/slither/wiki/Detector-Documentation#unused-return)
