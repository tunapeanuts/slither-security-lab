# missing-inheritance: 実装しているのに宣言しない

[English](README.md) | 日本語

`Vault` は `IVault` の関数をすべて持っているが、`is IVault` と宣言していない。
宣言がないと、関数がインターフェースと合っているかをコンパイラが確かめないので、あとの変更でインターフェースと食い違っても何のエラーも出ない。読む人にも、`Vault` が `IVault` のつもりだとわからない。
`fixed.sol` は `contract Vault is IVault` と宣言する。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/missing-inheritance/vulnerable.sol --detect missing-inheritance
slither lessons/missing-inheritance/fixed.sol --detect missing-inheritance
```

次の課題 unimplemented-functions で、インターフェースを宣言するとコンパイラが何を見つけるかを見る。

参考: [Missing inheritance](https://github.com/crytic/slither/wiki/Detector-Documentation#missing-inheritance)
