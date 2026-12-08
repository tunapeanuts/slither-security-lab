# incorrect-modifier: A modifier that skips silently

English | [日本語](README.ja.md)

`onlyOwner` runs the function body only when the caller is the owner. Otherwise it simply does nothing, and the function returns its default value.
A call from anyone else succeeds and returns `0`. The caller, or a contract that called `withdraw`, has no sign that nothing happened.
`fixed.sol` uses `require`, so a call from anyone else reverts.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/incorrect-modifier/vulnerable.sol --detect incorrect-modifier
slither lessons/incorrect-modifier/fixed.sol --detect incorrect-modifier
```

A modifier should either run `_` or revert on every path.

See also: [Incorrect modifier](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-modifier)
