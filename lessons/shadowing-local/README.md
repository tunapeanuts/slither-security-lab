# shadowing-local: owner = owner

English | [日本語](README.ja.md)

The parameter of `transferOwnership` is named `owner`, the same as the state variable. Inside the function, `owner` means the parameter.
`owner = owner` assigns the parameter to itself, and the real owner never changes. The call succeeds, so the old owner believes control has moved, for example to a new multisig, while it has not.
`fixed.sol` names the parameter `newOwner`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/shadowing-local/vulnerable.sol --detect shadowing-local
slither lessons/shadowing-local/fixed.sol --detect shadowing-local
```

solc warns about this shadowing, but the code still compiles. Prefixes such as `_owner` or `newOwner` keep the names apart.

See also: [Local variable shadowing](https://github.com/crytic/slither/wiki/Detector-Documentation#local-variable-shadowing)
