# immutable-states: An owner set once

English | [日本語](README.ja.md)

`owner` is set in the constructor and never changed afterwards, but it is an ordinary state variable, so every read goes to storage.
An `immutable` variable is also set in the constructor, but its value is then written into the deployed code, so reading it is as cheap as a constant.
`fixed.sol` declares `owner` as `immutable`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/immutable-states/vulnerable.sol --detect immutable-states
slither lessons/immutable-states/fixed.sol --detect immutable-states
```

Use `constant` when the value is known when you write the code, and `immutable` when it is known only at deployment, like `msg.sender`.

See also: [State variables that could be declared immutable](https://github.com/crytic/slither/wiki/Detector-Documentation#state-variables-that-could-be-declared-immutable)
