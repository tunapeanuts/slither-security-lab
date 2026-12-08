# storage-array: 負の数で起きるコンパイラのバグ

[English](README.md) | 日本語

solc 0.4.7 から 0.5.9 には、符号付き整数の配列を型の違う storage 配列に代入すると、保存される値が壊れるバグがあった。
`reset()` は `deltas`（`int256` の配列）に `[-1, -1, -1]`（`int8` の配列）を書くが、該当するコンパイラでは -1 ではない値が保存されることがある。
コード自体に誤りはない。`fixed.sol` は同じコントラクトを、バグが直った solc 0.5.17 向けにしたもの。

この課題には solc 0.5.9 と 0.5.17 が必要（`solc-select install 0.5.9 0.5.17`）。
リポジトリのルートで、ファイルごとにコンパイラを指定して試す。

```sh
SOLC_VERSION=0.5.9 slither lessons/storage-array/vulnerable.sol --detect storage-array
SOLC_VERSION=0.5.17 slither lessons/storage-array/fixed.sol --detect storage-array
```

Slither はバグのある版のコンパイラを使うときだけこれを報告する。pragma は `^0.5.0` ではなく `pragma solidity 0.5.17;` のように、既知のバグがない版に固定する。

参考: [Signed storage integer array compiler bug](https://github.com/crytic/slither/wiki/Detector-Documentation#storage-signed-integer-array)
