# incorrect-return: A return that ends everything

English | [日本語](README.ja.md)

In assembly, `return(p, s)` does not return from the current function. It ends the whole call and hands memory back to the caller.
`_fee` uses it to mean "no fee" for deposits under 1000 wei, so `deposit()` stops right there. The Ether stays in the contract, but the depositor's balance is never credited.
`fixed.sol` moves the logic into an assembly function and leaves it with `leave`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/incorrect-return/vulnerable.sol --detect incorrect-return
slither lessons/incorrect-return/fixed.sol --detect incorrect-return
```

`leave` only works inside a function defined in assembly. To leave a Solidity function early, close the assembly block and use a Solidity `return`.

See also: [If a `return` is incorrectly used in assembly mode.](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-return-in-assembly)
