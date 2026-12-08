# incorrect-equality: Comparing a balance exactly

English | [日本語](README.ja.md)

`vulnerable.sol` only succeeds when the balance is exactly `GOAL`. Ether can be forced into a contract, for example with `selfdestruct`, so once the balance is pushed off `GOAL` the goal can never be reached.
`fixed.sol` compares with `>=`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/incorrect-equality/vulnerable.sol --detect incorrect-equality
slither lessons/incorrect-equality/fixed.sol --detect incorrect-equality
```

A condition that compares a balance or token amount with `==` can be blocked just by nudging the value.

See also: [Dangerous strict equalities](https://github.com/crytic/slither/wiki/Detector-Documentation#dangerous-strict-equalities)
