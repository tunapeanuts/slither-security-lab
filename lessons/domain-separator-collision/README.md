# domain-separator-collision: A name that hides DOMAIN_SEPARATOR

English | [日本語](README.ja.md)

A contract finds a function by its selector, the first 4 bytes of the hash of its signature. `fopwCDKKK()` has the selector `0x3644e515`, the same as `DOMAIN_SEPARATOR()`.
A wallet or contract that asks `Coin` for `DOMAIN_SEPARATOR()` to build a permit signature runs `fopwCDKKK` instead and gets zero, a value that has nothing to do with this token.
The name looks harmless, so a reader of the code does not notice. `fixed.sol` has a real `DOMAIN_SEPARATOR()` that returns the EIP-712 domain.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/domain-separator-collision/vulnerable.sol --detect domain-separator-collision
slither lessons/domain-separator-collision/fixed.sol --detect domain-separator-collision
```

Slither also reports a `DOMAIN_SEPARATOR()` that does not return `bytes32`.

See also: [Domain separator collision](https://github.com/crytic/slither/wiki/Detector-Documentation#domain-separator-collision)
