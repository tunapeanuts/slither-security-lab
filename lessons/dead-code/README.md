# dead-code: A check nobody calls

English | [日本語](README.ja.md)

`Vault` has `_checkOwner`, but nothing calls it.
Slither reports it as unused code. Here the real problem is bigger: `withdraw` was meant to call it, and without the check anyone can withdraw.
`fixed.sol` calls `_checkOwner()` at the start of `withdraw`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/dead-code/vulnerable.sol --detect dead-code
slither lessons/dead-code/fixed.sol --detect dead-code
```

Unused code is often just clutter to delete. Before deleting it, check whether something was supposed to use it.

See also: [Dead-code](https://github.com/crytic/slither/wiki/Detector-Documentation#dead-code)
