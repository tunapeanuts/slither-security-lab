# function-init-state: A fee computed too early

English | [日本語](README.ja.md)

`fee` is initialized with `defaultFee()`, which reads `price`.
State variables are initialized in the order they are declared. When `fee` is set, `price` is still zero, so `fee` ends up zero, not 1% of 1 ether.
`fixed.sol` sets `fee` in the constructor, after every state variable has its initial value.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/function-init-state/vulnerable.sol --detect function-init-state
slither lessons/function-init-state/fixed.sol --detect function-init-state
```

Initializing a state variable with a constant or a literal is fine. The risk comes from functions and other state variables.

See also: [Function Initializing State](https://github.com/crytic/slither/wiki/Detector-Documentation#function-initializing-state)
