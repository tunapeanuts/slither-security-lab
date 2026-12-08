# enum-conversion: 存在しない enum の値

[English](README.md) | 日本語

`setStatus` は数値を `Status` に変換する。`Status` の値は 0、1、2 の三つしかない。
solc 0.4.5 より前は、この変換が確かめられなかった。`setStatus(1, 7)` は存在しない状態 7 を保存し、三つのどれかだと思っているコードがおかしくなる。
0.4.5 からは、範囲外の変換は例外になる。`fixed.sol` は同じコードを solc 0.4.26 でコンパイルする。

この課題には solc 0.4.4 と 0.4.26 が必要（`solc-select install 0.4.4 0.4.26`）。
リポジトリのルートで、ファイルごとにコンパイラを指定して試す。

```sh
SOLC_VERSION=0.4.4 slither lessons/enum-conversion/vulnerable.sol --detect enum-conversion
SOLC_VERSION=0.4.26 slither lessons/enum-conversion/fixed.sol --detect enum-conversion
```

High の章の storage-array と同じく、バグはコンパイラにあるので、直し方は新しいコンパイラを使うことだ。

参考: [Dangerous enum conversion](https://github.com/crytic/slither/wiki/Detector-Documentation#dangerous-enum-conversion)
