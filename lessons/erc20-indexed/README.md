# erc20-indexed: A Transfer event without indexes

English | [日本語](README.ja.md)

ERC-20 says the `from` and `to` of `Transfer` are `indexed`. In `vulnerable.sol` neither is.
Wallets and block explorers find a user's transfers by filtering on these two fields. With `Coin`, they cannot, and the user's history looks empty.
`fixed.sol` declares both as `indexed`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/erc20-indexed/vulnerable.sol --detect erc20-indexed
slither lessons/erc20-indexed/fixed.sol --detect erc20-indexed
```

Slither reports each missing index, so the vulnerable file gives two results.

See also: [Unindexed ERC20 event parameters](https://github.com/crytic/slither/wiki/Detector-Documentation#unindexed-erc20-event-parameters)
