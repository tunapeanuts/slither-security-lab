# costly-loop: Writing storage in a loop

English | [日本語](README.ja.md)

`drop` adds to `totalDropped` once for every user. `totalDropped` is a state variable, so each addition writes to storage, one of the most expensive operations.
With a long list, the gas cost grows quickly, and the call may no longer fit in a block.
`fixed.sol` adds `amount * users.length` once, after the loop.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/costly-loop/vulnerable.sol --detect costly-loop
slither lessons/costly-loop/fixed.sol --detect costly-loop
```

`balanceOf[users[i]]` is also written in the loop, but each write goes to a different slot and cannot be combined, so Slither does not report it.

See also: [Costly operations inside a loop](https://github.com/crytic/slither/wiki/Detector-Documentation#costly-operations-inside-a-loop)
