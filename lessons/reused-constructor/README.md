# reused-constructor: Arguments given twice

English | [日本語](README.ja.md)

`Store` passes 100 to the `Fees` constructor, and `DiscountStore` passes 50 to the same constructor.
solc 0.4 only warns. A base constructor runs once, so only one of the two values can be used. For `DiscountStore` the compiled code uses 50 and silently drops the 100 that `Store` asked for. Code written for `Store` can no longer rely on its own fee.
`fixed.sol` makes `Store` take the fee as a constructor argument, so the value is passed in one place only.

This lesson needs solc 0.4.26 (`solc-select install 0.4.26`).
From the repository root, run `export SOLC_VERSION=0.4.26` once, then try:

```sh
slither lessons/reused-constructor/vulnerable.sol --detect reused-constructor
slither lessons/reused-constructor/fixed.sol --detect reused-constructor
```

From solc 0.5.0, giving base constructor arguments twice is an error, so this lesson uses solc 0.4.26.

See also: [Reused base constructors](https://github.com/crytic/slither/wiki/Detector-Documentation#reused-base-constructors)
