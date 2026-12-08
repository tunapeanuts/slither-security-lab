# controlled-delegatecall: Where delegatecall goes

English | [日本語](README.ja.md)

`delegatecall` runs another contract's code against the caller's storage.
`vulnerable.sol` takes `target` and the call data from the caller, so anyone can choose where execution is delegated.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/controlled-delegatecall/vulnerable.sol --detect controlled-delegatecall
slither lessons/controlled-delegatecall/fixed.sol --detect controlled-delegatecall
```

`fixed.sol` fixes a trusted callee at construction and uses a plain `call`.
A `call` uses the callee's own storage, so replacing `delegatecall` with it also changes the behavior.
Compare the two in the code.

See also: [Controlled Delegatecall](https://github.com/crytic/slither/wiki/Detector-Documentation#controlled-delegatecall)
