# void-cst: 存在しないコンストラクタを呼ぶ

[English](README.md) | 日本語

`Shop` のコンストラクタは、親コントラクトを準備するつもりで `Pausable()` を呼ぶ。しかし `Pausable` にはコンストラクタがないので、この呼び出しは何もしない。
作者は店が開くと思っていたが、`paused` は `true` のままで、`buy` はいつも revert する。
`fixed.sol` は `_unpause()` を明示的に呼ぶ。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/void-cst/vulnerable.sol --detect void-cst
slither lessons/void-cst/fixed.sol --detect void-cst
```

solc は中身のない呼び出しを警告なしに受け入れる。何もしないことは、親コントラクトを読むか、detector を使わないとわからない。

参考: [Void constructor](https://github.com/crytic/slither/wiki/Detector-Documentation#void-constructor)
