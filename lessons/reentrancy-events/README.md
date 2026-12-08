# reentrancy-events: Events in the wrong order

English | [日本語](README.ja.md)

`claim` emits `Claimed` after the token transfer.
If the token calls the receiver and the receiver triggers more events, those events are logged before `Claimed`. Off-chain tools that rebuild history from the order of events then get a wrong picture.
`fixed.sol` emits `Claimed` before the transfer.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/reentrancy-events/vulnerable.sol --detect reentrancy-events
slither lessons/reentrancy-events/fixed.sol --detect reentrancy-events
```

This is the version of reentrancy-benign where the counter is already fixed, so only the event comes after the call.

See also: [Reentrancy vulnerabilities](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities-4)
