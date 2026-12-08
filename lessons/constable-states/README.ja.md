# constable-states: 変わらない価格

[English](README.md) | 日本語

`price` は状態変数だが、どこからも変更されない。
`buy` のたびにストレージから読むので、毎回ガスがかかる。`constant` ならコントラクトのコードに値が書き込まれるので、読むのにほとんどガスがかからない。値が変わらないことも、読む人にすぐわかる。
`fixed.sol` は `PRICE` を `constant` と宣言する。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/constable-states/vulnerable.sol --detect constable-states
slither lessons/constable-states/fixed.sol --detect constable-states
```

naming-convention の課題で見たとおり、定数は UPPER_CASE で名づけるのが決まりだ。

参考: [State variables that could be declared constant](https://github.com/crytic/slither/wiki/Detector-Documentation#state-variables-that-could-be-declared-constant)
