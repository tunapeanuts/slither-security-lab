# shadowing-state: Two owners

English | [日本語](README.ja.md)

`Safe` declares its own `owner`, which hides the `owner` in `Owned`.
`transferOwnership` writes `Safe.owner`, but `onlyOwner` keeps checking `Owned.owner`. Ownership looks transferred, and the public `owner()` even reports the new owner, yet the old owner keeps control of `withdraw`.
`fixed.sol` removes the second declaration.

This lesson needs solc 0.5.17 (`solc-select install 0.5.17`).
From the repository root, run `export SOLC_VERSION=0.5.17` once, then try:

```sh
slither lessons/shadowing-state/vulnerable.sol --detect shadowing-state
slither lessons/shadowing-state/fixed.sol --detect shadowing-state
```

Since solc 0.6.0, declaring a state variable with the same name as an inherited one is an error. This lesson uses solc 0.5.17 to show the older behavior, which Slither still checks for.

See also: [State variables shadowing](https://github.com/crytic/slither/wiki/Detector-Documentation#state-variable-shadowing)
