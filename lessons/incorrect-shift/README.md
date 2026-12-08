# incorrect-shift: Shifting the wrong way round

English | [日本語](README.ja.md)

In assembly, `shr(x, y)` shifts `y` right by `x` bits, which is the reverse of what many people expect.
`high` writes `shr(packed, 128)`. That shifts the number 128 by `packed` bits and almost always returns 0.
`fixed.sol` writes `shr(128, packed)`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/incorrect-shift/vulnerable.sol --detect incorrect-shift
slither lessons/incorrect-shift/fixed.sol --detect incorrect-shift
```

Slither prints the operation as `128 >> packed`, which makes the mistake easy to see. `shl` and `sar` take their arguments in the same order.

See also: [The order of parameters in a shift instruction is incorrect.](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-shift-in-assembly)
