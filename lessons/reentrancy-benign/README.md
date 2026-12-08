# reentrancy-benign: A counter updated too late

English | [日本語](README.ja.md)

`claim` sends the reward and then increases `claims`.
The reward itself is safe, because `rewardOf` is set to zero before the transfer. But a token that calls the receiver can let it run code while `claims` is still the old value, and anything that reads `claims` at that moment gets a wrong number.
`fixed.sol` increases `claims` before the transfer.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/reentrancy-benign/vulnerable.sol --detect reentrancy-benign
slither lessons/reentrancy-benign/fixed.sol --detect reentrancy-benign
```

Slither calls this case benign because it found no way to steal funds. The fix is the same as for the other reentrancy detectors: update state before the external call.

See also: [Reentrancy vulnerabilities](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities-3)
