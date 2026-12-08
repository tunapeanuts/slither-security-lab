# void-cst: Calling a constructor that does not exist

English | [日本語](README.ja.md)

`Shop`'s constructor calls `Pausable()`, as if that would set up the base contract. But `Pausable` has no constructor, so the call does nothing.
The author expected the shop to open, but `paused` stays `true` and `buy` always reverts.
`fixed.sol` calls `_unpause()` explicitly.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/void-cst/vulnerable.sol --detect void-cst
slither lessons/void-cst/fixed.sol --detect void-cst
```

solc accepts the empty call without a warning, so only reading the base contract, or a detector, shows that it does nothing.

See also: [Void constructor](https://github.com/crytic/slither/wiki/Detector-Documentation#void-constructor)
