# constant-function-state: A view that writes

English | [日本語](README.ja.md)

`latestPrice` is declared `view` but increases `reads`. solc 0.4 only warns about this.
From solc 0.5.0, calls to `view` functions use `STATICCALL`, which reverts on any write. Every contract built with a newer compiler that reads the price through a `view` interface fails.
`fixed.sol` drops `view`, since the function really does change state.

This lesson needs solc 0.4.26 (`solc-select install 0.4.26`).
From the repository root, run `export SOLC_VERSION=0.4.26` once, then try:

```sh
slither lessons/constant-function-state/vulnerable.sol --detect constant-function-state
slither lessons/constant-function-state/fixed.sol --detect constant-function-state
```

From solc 0.5.0 the compiler rejects the vulnerable code, so this lesson uses solc 0.4.26.

See also: [Constant functions changing the state](https://github.com/crytic/slither/wiki/Detector-Documentation#constant-functions-changing-the-state)
