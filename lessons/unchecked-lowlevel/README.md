# unchecked-lowlevel: Narrow the detectors and confirm the fix

English | [日本語](README.ja.md)

A low-level `call` reports failure as a `bool` instead of reverting.
If the return value is ignored, `forward` looks successful even when the transfer failed.

## Steps

Run this from the repository root.

```sh
export SOLC_VERSION=0.8.20
slither lessons/unchecked-lowlevel/vulnerable.sol --detect unchecked-lowlevel
slither lessons/unchecked-lowlevel/vulnerable.sol --detect unchecked-lowlevel --json -
```

When you try the commands in your own shell, run the `export` once first. `./lab` sets it for each lesson.

In the JSON, look for `check`, `impact`, `confidence` and `elements` under `results.detectors`.
`fixed.sol` checks the return value and reverts on failure.

```sh
slither lessons/unchecked-lowlevel/fixed.sol --detect unchecked-lowlevel
```

See also: [Detector Documentation](https://github.com/crytic/slither/wiki/Detector-Documentation#unchecked-low-level-calls)
