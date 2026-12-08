# divide-before-multiply: Dividing too early

English | [日本語](README.ja.md)

The fee in `pay` is `amount / 10_000 * FEE_BPS`.
Integer division drops the remainder, so any payment below 10,000 wei pays no fee, and a payment of 19,999 wei pays the same fee as 10,000 wei.
Splitting a large payment into small ones avoids the fee completely.
`fixed.sol` multiplies first: `amount * FEE_BPS / 10_000`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/divide-before-multiply/vulnerable.sol --detect divide-before-multiply
slither lessons/divide-before-multiply/fixed.sol --detect divide-before-multiply
```

Multiplying first can overflow for very large numbers. Solidity 0.8 reverts instead of wrapping around, so the risk is a failed call, not a wrong result.

See also: [Divide before multiply](https://github.com/crytic/slither/wiki/Detector-Documentation#divide-before-multiply)
