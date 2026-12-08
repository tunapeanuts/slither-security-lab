# abiencoderv2-array: 入れ子の配列を誤ってエンコードする

[English](README.md) | 日本語

`pragma experimental ABIEncoderV2` を使うと、solc 0.4.7 から 0.5.9 は storage にある配列の配列や構造体の配列を誤ってエンコードすることがあった。
`snapshot()` は保存された `grid` を `abi.encode` に渡すので、返るバイト列が保存内容と一致しないことがある。
storage-array の課題と同じく、コード自体に誤りはない。`fixed.sol` は同じコントラクトを solc 0.5.17 向けにしたもの。

この課題には solc 0.5.9 と 0.5.17 が必要（`solc-select install 0.5.9 0.5.17`）。
リポジトリのルートで、ファイルごとにコンパイラを指定して試す。

```sh
SOLC_VERSION=0.5.9 slither lessons/abiencoderv2-array/vulnerable.sol --detect abiencoderv2-array
SOLC_VERSION=0.5.17 slither lessons/abiencoderv2-array/fixed.sol --detect abiencoderv2-array
```

同じバグは、そうした配列を渡すイベントや外部呼び出しにも及ぶ。ABI coder v2 は solc 0.8.0 で既定になり、実験的な機能ではなくなった。

参考: [Storage abiencoderv2 array](https://github.com/crytic/slither/wiki/Detector-Documentation#storage-abiencoderv2-array)
