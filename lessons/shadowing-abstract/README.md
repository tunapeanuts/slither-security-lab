# shadowing-abstract: Two admins

English | [日本語](README.ja.md)

`VaultStorage` only declares variables. `Vault` declares `admin` again, which hides the `admin` in `VaultStorage`.
The constructor sets `Vault.admin`, but `Pausable.pause` checks `VaultStorage.admin`, which stays `address(0)`. Nobody can pause the vault, even in an emergency.
`fixed.sol` removes the second declaration and sets the inherited `admin`.

This lesson needs solc 0.5.17 (`solc-select install 0.5.17`).
From the repository root, run `export SOLC_VERSION=0.5.17` once, then try:

```sh
slither lessons/shadowing-abstract/vulnerable.sol --detect shadowing-abstract
slither lessons/shadowing-abstract/fixed.sol --detect shadowing-abstract
```

This is shadowing-state from the High chapter, for a base contract with no implemented functions. Like that lesson, it uses solc 0.5.17, because 0.6.0 and later reject the code.

See also: [State variable shadowing from abstract contracts](https://github.com/crytic/slither/wiki/Detector-Documentation#state-variable-shadowing-from-abstract-contracts)
