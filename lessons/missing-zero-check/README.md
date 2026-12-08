# missing-zero-check: Handing the vault to nobody

English | [日本語](README.ja.md)

`setOwner` accepts any address, including `address(0)`.
A zero address is easy to send by mistake, for example from a script with an empty variable. Nobody holds the key for `address(0)`, so after that call nobody can withdraw, and the Ether is locked for good.
`fixed.sol` rejects `address(0)`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/missing-zero-check/vulnerable.sol --detect missing-zero-check
slither lessons/missing-zero-check/fixed.sol --detect missing-zero-check
```

A zero check does not catch a wrong address that is not zero. For ownership, a two-step transfer, where the new owner must accept, is safer still.

See also: [Missing zero address validation](https://github.com/crytic/slither/wiki/Detector-Documentation#missing-zero-address-validation)
