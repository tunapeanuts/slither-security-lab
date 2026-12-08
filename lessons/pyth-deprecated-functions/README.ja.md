# pyth-deprecated-functions: 非推奨の Pyth 関数

[English](README.md) | 日本語

`maxBorrow` は、Pyth が非推奨にした `getPrice` で価格を読む。
`getPrice` は、Pyth のコントラクトが決めた期限より新しければどんな価格でも受け付ける。期限を呼び出し側は選べない。
`fixed.sol` は `getPriceNoOlderThan` を使い、許す古さ（60 秒）を呼び出しに書く。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/pyth-deprecated-functions/vulnerable.sol --detect pyth-deprecated-functions
slither lessons/pyth-deprecated-functions/fixed.sol --detect pyth-deprecated-functions
```

`IPyth` はファイルの中に書いてある。detector は、インターフェースの名前と非推奨の関数名でこれを見分ける。

参考: [Pyth deprecated functions](https://github.com/crytic/slither/wiki/Detector-Documentation#pyth-deprecated-functions)
