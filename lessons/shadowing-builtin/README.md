# shadowing-builtin: A require that does not stop

English | [日本語](README.ja.md)

`Bank` defines its own function named `require`, which emits an event instead of reverting. Inside `Bank` it replaces Solidity's built-in `require`.
The owner check in `sweep` now only logs a failure and carries on, so anyone can empty the bank.
`fixed.sol` removes the custom `require`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/shadowing-builtin/vulnerable.sol --detect shadowing-builtin
slither lessons/shadowing-builtin/fixed.sol --detect shadowing-builtin
```

The same goes for any built-in name, such as `assert`, `keccak256` or `this`. solc only warns.

See also: [Built-in Symbol Shadowing](https://github.com/crytic/slither/wiki/Detector-Documentation#builtin-symbol-shadowing)
