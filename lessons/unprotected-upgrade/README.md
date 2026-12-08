# unprotected-upgrade: An implementation anyone can take over

English | [日本語](README.ja.md)

`Wallet` is meant to run behind a proxy and is set up with `initialize`.
Nobody calls `initialize` on the implementation contract itself, so anyone can call it there, become `owner`, and use `execute` to `delegatecall` code that runs `selfdestruct`. Every proxy that points at the implementation then breaks.
`fixed.sol` calls `_disableInitializers()` in the constructor, so the implementation can never be initialized.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/unprotected-upgrade/vulnerable.sol --detect unprotected-upgrade
slither lessons/unprotected-upgrade/fixed.sol --detect unprotected-upgrade
```

`Initializable` here is a small stand-in for OpenZeppelin's contract of the same name. Slither looks for the `initializer` modifier and a call to `_disableInitializers()`.
Since the Cancun upgrade (EIP-6780), `selfdestruct` usually leaves the code in place, but whoever initializes the implementation still controls it.

See also: [Unprotected upgradeable contract](https://github.com/crytic/slither/wiki/Detector-Documentation#unprotected-upgradeable-contract)
