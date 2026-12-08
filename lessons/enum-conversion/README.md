# enum-conversion: An enum value that does not exist

English | [日本語](README.ja.md)

`setStatus` turns a number into `Status`, which has only three values: 0, 1 and 2.
Before solc 0.4.5 the conversion was not checked. `setStatus(1, 7)` stores 7, a status that does not exist, and code that expects one of the three values goes wrong.
From 0.4.5 an out-of-range conversion throws. `fixed.sol` has the same code and is compiled with solc 0.4.26.

This lesson needs solc 0.4.4 and 0.4.26 (`solc-select install 0.4.4 0.4.26`).
From the repository root, give each file its own compiler:

```sh
SOLC_VERSION=0.4.4 slither lessons/enum-conversion/vulnerable.sol --detect enum-conversion
SOLC_VERSION=0.4.26 slither lessons/enum-conversion/fixed.sol --detect enum-conversion
```

Like storage-array in the High chapter, the bug is in the compiler, so the fix is a newer compiler.

See also: [Dangerous enum conversion](https://github.com/crytic/slither/wiki/Detector-Documentation#dangerous-enum-conversion)
