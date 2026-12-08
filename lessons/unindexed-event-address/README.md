# unindexed-event-address: An event you cannot search

English | [日本語](README.ja.md)

`Deposited` records who deposited, but `user` is not `indexed`.
Only indexed parameters can be used to filter logs. To find one user's deposits, a wallet or indexer must download every `Deposited` event and check each one.
`fixed.sol` marks `user` as `indexed`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/unindexed-event-address/vulnerable.sol --detect unindexed-event-address
slither lessons/unindexed-event-address/fixed.sol --detect unindexed-event-address
```

An event can have up to three indexed parameters.

See also: [Unindexed event address parameters](https://github.com/crytic/slither/wiki/Detector-Documentation#unindexed-event-address-parameters)
