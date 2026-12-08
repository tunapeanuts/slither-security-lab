# incorrect-using-for: A using that attaches nothing

English | [日本語](README.ja.md)

The file says `using Percent for uint256`, but `percentOf` takes a `uint128`. No function in `Percent` can be attached to `uint256`, so the line does nothing.
The author had to fall back to `Percent.percentOf(uint128(amount), 3)`, and the conversion to `uint128` silently cuts off large amounts.
`fixed.sol` makes `percentOf` take a `uint256` and calls `amount.percentOf(3)`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/incorrect-using-for/vulnerable.sol --detect incorrect-using-for
slither lessons/incorrect-using-for/fixed.sol --detect incorrect-using-for
```

Slither checks `using … for` written at the top level of a file, outside any contract.

See also: [Incorrect usage of using-for statement](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-usage-of-using-for-statement)
