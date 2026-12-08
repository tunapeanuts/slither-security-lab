# uninitialized-fptr-cst: Calling a function pointer too early

English | [日本語](README.ja.md)

The constructor calls `rule` before assigning `doubled` to it.
In solc 0.4.5 to 0.4.25 and 0.5.0 to 0.5.8, calling an internal function pointer that was never assigned, inside a constructor, does not always revert. It can jump to unexpected code, and `limit` can end up with any value.
`fixed.sol` assigns `rule` first and calls it after.

This lesson needs solc 0.4.22 (`solc-select install 0.4.22`).
From the repository root, run `export SOLC_VERSION=0.4.22` once, then try:

```sh
slither lessons/uninitialized-fptr-cst/vulnerable.sol --detect uninitialized-fptr-cst
slither lessons/uninitialized-fptr-cst/fixed.sol --detect uninitialized-fptr-cst
```

This is a compiler bug, fixed in solc 0.4.26 and 0.5.9. This lesson uses solc 0.4.22, which still has the bug, for both files.

See also: [Uninitialized function pointers in constructors](https://github.com/crytic/slither/wiki/Detector-Documentation#uninitialized-function-pointers-in-constructors)
