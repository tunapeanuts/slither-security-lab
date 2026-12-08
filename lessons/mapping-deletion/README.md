# mapping-deletion: delete does not empty a mapping

English | [日本語](README.ja.md)

`close` uses `delete wallets[msg.sender]` to reset the wallet. `delete` sets `balance` to zero, but it cannot clear the `canSpend` mapping inside the struct.
If the owner later deposits again, everyone they once allowed can still spend from the wallet.
`fixed.sol` keeps a `version` number. `close` increases it, so permissions given for an earlier version no longer count.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/mapping-deletion/vulnerable.sol --detect mapping-deletion
slither lessons/mapping-deletion/fixed.sol --detect mapping-deletion
```

Solidity cannot list the keys of a mapping, so it has no way to delete them. Plan for this when a struct holds a mapping.

See also: [Deletion on mapping containing a structure](https://github.com/crytic/slither/wiki/Detector-Documentation#deletion-on-mapping-containing-a-structure)
