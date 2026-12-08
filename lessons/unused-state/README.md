# unused-state: A limit that limits nothing

English | [日本語](README.ja.md)

`Faucet` declares `maxPerCall`, but no function reads it.
The name suggests each call is limited to 0.1 ether. In fact `drip` sends any amount, so one call can empty the faucet.
`fixed.sol` checks `amount <= maxPerCall`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/unused-state/vulnerable.sol --detect unused-state
slither lessons/unused-state/fixed.sol --detect unused-state
```

An unused variable also takes up storage and costs gas when the contract is deployed. Remove it, or use it as intended.

See also: [Unused state variable](https://github.com/crytic/slither/wiki/Detector-Documentation#unused-state-variable)
