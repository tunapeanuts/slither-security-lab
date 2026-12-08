# uninitialized-state: A treasury that was never set

English | [日本語](README.ja.md)

`treasury` is never assigned, so it stays `address(0)`.
`sweep()` sends everything collected to that address, and the Ether is gone for good.
`fixed.sol` sets `treasury` in the constructor.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/uninitialized-state/vulnerable.sol --detect uninitialized-state
slither lessons/uninitialized-state/fixed.sol --detect uninitialized-state
```

Every type in Solidity starts at zero, so the compiler says nothing about a variable that is never set.

See also: [Uninitialized state variables](https://github.com/crytic/slither/wiki/Detector-Documentation#uninitialized-state-variables)
