# optimism-deprecation: A retired Optimism contract

English | [日本語](README.ja.md)

On Optimism, system contracts live at fixed addresses. `Snapshot` reads the L1 block number from `L1BlockNumber` at `0x42…13`.
Optimism has deprecated `L1BlockNumber`. Deprecated system contracts may stop being maintained or be removed in a later upgrade.
`fixed.sol` uses `L1Block` at `0x42…15`, which Optimism recommends instead.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/optimism-deprecation/vulnerable.sol --detect optimism-deprecation
slither lessons/optimism-deprecation/fixed.sol --detect optimism-deprecation
```

The detector recognizes these contracts by their constant addresses, so the interfaces in the file can use any name.

See also: [Optimism deprecated predeploy or function](https://github.com/crytic/slither/wiki/Detector-Documentation#optimism-deprecated-predeploy-or-function)
