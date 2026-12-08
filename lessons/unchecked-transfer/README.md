# unchecked-transfer: The return value of a token transfer

English | [日本語](README.ja.md)

Some ERC20 tokens report a failed `transfer` by returning `false`. `vulnerable.sol` throws that value away, so a failed transfer still wipes the credit.
`fixed.sol` checks the return value with `require`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/unchecked-transfer/vulnerable.sol --detect unchecked-transfer
slither lessons/unchecked-transfer/fixed.sol --detect unchecked-transfer
```

Some older tokens return nothing at all, so real code often uses OpenZeppelin's `SafeERC20`.

See also: [Unchecked tokens transfer](https://github.com/crytic/slither/wiki/Detector-Documentation#unchecked-transfer)
