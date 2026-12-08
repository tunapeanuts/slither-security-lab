# delegatecall-loop: Reusing msg.value with multicall

English | [日本語](README.ja.md)

`multicall` is `payable` and runs each call with `delegatecall`, so every call sees the same `msg.value`.
Put `deposit()` in the list ten times and 1 ether is credited ten times.
`fixed.sol` makes `multicall` non-payable.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/delegatecall-loop/vulnerable.sol --detect delegatecall-loop
slither lessons/delegatecall-loop/fixed.sol --detect delegatecall-loop
```

`delegatecall` keeps the original `msg.sender` and `msg.value`. That is what makes multicall convenient, and also what makes it dangerous with Ether.

See also: [Payable functions using `delegatecall` inside a loop](https://github.com/crytic/slither/wiki/Detector-Documentation/#payable-functions-using-delegatecall-inside-a-loop)
