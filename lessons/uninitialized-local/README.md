# uninitialized-local: A local that stays zero

English | [日本語](README.ja.md)

`pay` sends the salary to `to`. `to` is set only when the employee has registered a payout address.
Otherwise `to` keeps its default value, `address(0)`, and the Ether is sent there and lost for good.
`fixed.sol` starts `to` as the employee's own address.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/uninitialized-local/vulnerable.sol --detect uninitialized-local
slither lessons/uninitialized-local/fixed.sol --detect uninitialized-local
```

Solidity sets a local variable it was not given a value to zero. The code compiles without errors, so a forgotten value is easy to miss.

See also: [Uninitialized local variables](https://github.com/crytic/slither/wiki/Detector-Documentation#uninitialized-local-variables)
