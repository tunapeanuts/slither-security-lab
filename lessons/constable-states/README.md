# constable-states: A price that never changes

English | [日本語](README.ja.md)

`price` is a state variable, but nothing ever changes it.
Every `buy` reads it from storage, which costs gas each time. A `constant` is written into the contract's code instead, so reading it costs almost nothing, and readers can see at once that it never changes.
`fixed.sol` declares `PRICE` as a `constant`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/constable-states/vulnerable.sol --detect constable-states
slither lessons/constable-states/fixed.sol --detect constable-states
```

By convention, constants are named in UPPER_CASE, as in the naming-convention lesson.

See also: [State variables that could be declared constant](https://github.com/crytic/slither/wiki/Detector-Documentation#state-variables-that-could-be-declared-constant)
