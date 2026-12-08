# protected-vars: Telling Slither who may write

English | [日本語](README.ja.md)

The comment `@custom:security write-protection="onlyOwner()"` tells Slither that only functions using `onlyOwner` may write `owner`.
`transferOwnership` follows the rule, but `recoverOwnership` forgot the modifier, so anyone can make themselves the owner.
`fixed.sol` adds `onlyOwner` to `recoverOwnership`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/protected-vars/vulnerable.sol --detect protected-vars
slither lessons/protected-vars/fixed.sol --detect protected-vars
```

This detector only checks variables that carry the comment. Write the rule down once, and Slither checks every function added later too.
`owner` is set where it is declared because Slither would also hold a constructor to the rule.

See also: [Detected unprotected variables](https://github.com/crytic/slither/wiki/Detector-Documentation#protected-variables)
