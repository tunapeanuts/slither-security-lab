# events-access: A silent change of owner

English | [日本語](README.ja.md)

`setOwner` changes who controls the vault but emits no event.
Wallets, block explorers and monitoring tools learn about changes from events. If the owner key is stolen and ownership is moved, nobody watching the contract is alerted.
`fixed.sol` emits `OwnerChanged` with the old and new owner.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/events-access/vulnerable.sol --detect events-access
slither lessons/events-access/fixed.sol --detect events-access
```

This lesson starts from the fixed version of missing-zero-check, so only the event is missing.

See also: [Missing events access control](https://github.com/crytic/slither/wiki/Detector-Documentation#missing-events-access-control)
