# incorrect-exp: ^ is not a power

English | [日本語](README.ja.md)

`mint` means to multiply by 10 to the 18th, but writes `10 ^ 18`.
In Solidity `^` is bitwise XOR, so `10 ^ 18` is 24, and each coin is worth 24 units instead of 10¹⁸.
`fixed.sol` uses `**`, the exponent operator.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/incorrect-exp/vulnerable.sol --detect incorrect-exp
slither lessons/incorrect-exp/fixed.sol --detect incorrect-exp
```

Slither skips `^` with a hexadecimal operand, such as `x ^ 0xff`, because that is usually meant as XOR.

See also: [Incorrect exponentiation](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-exponentiation)
