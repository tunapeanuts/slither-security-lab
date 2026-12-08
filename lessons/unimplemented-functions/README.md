# unimplemented-functions: abstract to make the error go away

English | [日本語](README.ja.md)

`Vault` inherits `IVault` but has no `withdraw`. The compiler said the contract should be marked `abstract`, and `vulnerable.sol` did just that.
Now it compiles, but an abstract contract cannot be deployed, and nothing reminds anyone that `withdraw` is missing.
`fixed.sol` implements `withdraw` and removes `abstract`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/unimplemented-functions/vulnerable.sol --detect unimplemented-functions
slither lessons/unimplemented-functions/fixed.sol --detect unimplemented-functions
```

Marking a contract `abstract` is right when it is meant as a base for others. Slither reports it when no other contract inherits it.

See also: [Unimplemented functions](https://github.com/crytic/slither/wiki/Detector-Documentation#unimplemented-functions)
