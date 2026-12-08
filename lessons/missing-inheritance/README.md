# missing-inheritance: Implements, but does not say so

English | [日本語](README.ja.md)

`Vault` has every function of `IVault`, but does not declare `is IVault`.
Without the declaration, the compiler does not check that the functions match the interface, so a later change can break the interface without any error. Readers also cannot tell that `Vault` is meant to be an `IVault`.
`fixed.sol` declares `contract Vault is IVault`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/missing-inheritance/vulnerable.sol --detect missing-inheritance
slither lessons/missing-inheritance/fixed.sol --detect missing-inheritance
```

The next lesson, unimplemented-functions, shows what the compiler catches once the interface is declared.

See also: [Missing inheritance](https://github.com/crytic/slither/wiki/Detector-Documentation#missing-inheritance)
