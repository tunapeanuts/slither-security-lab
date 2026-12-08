# return-leave: Returning two values the wrong way

English | [日本語](README.ja.md)

`_order` sets `lo` and `hi`, then writes them to memory and calls `return(0, 64)` to hand them back.
That `return` ends the whole call, so `width()` never gets to subtract. It returns the two encoded numbers instead, and a caller expecting one number reads the first, the smaller value.
`fixed.sol` drops the `mstore` and `return` lines. The named return values `lo` and `hi` come back as usual.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/return-leave/vulnerable.sol --detect return-leave
slither lessons/return-leave/fixed.sol --detect return-leave
```

This detector looks at internal functions with two return values that contain assembly. `incorrect-return` catches the same kind of `return` from the caller's side.

See also: [If a `return` is used instead of a `leave`.](https://github.com/crytic/slither/wiki/Detector-Documentation#return-instead-of-leave-in-assembly)
