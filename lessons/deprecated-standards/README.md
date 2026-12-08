# deprecated-standards: throw and suicide

English | [日本語](README.ja.md)

`Wallet` is written in old Solidity: `throw` to stop, `suicide` to destroy the contract.
Both were deprecated and are removed from solc 0.5.0. Unlike `require`, `throw` also cannot say why it stopped.
`fixed.sol` uses `require` and `selfdestruct`.

This lesson needs solc 0.4.26 (`solc-select install 0.4.26`).
From the repository root, run `export SOLC_VERSION=0.4.26` once, then try:

```sh
slither lessons/deprecated-standards/vulnerable.sol --detect deprecated-standards
slither lessons/deprecated-standards/fixed.sol --detect deprecated-standards
```

This lesson uses solc 0.4.26, the last compiler that accepts this code. `selfdestruct` itself is deprecated since solc 0.8.18, and since the Cancun upgrade it no longer deletes the contract in most cases.

See also: [Deprecated standards](https://github.com/crytic/slither/wiki/Detector-Documentation#deprecated-standards)
