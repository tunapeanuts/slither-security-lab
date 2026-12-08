# chronicle-unchecked-price: オラクルを無条件に信じる

[English](README.md) | 日本語

`maxBorrow` は Chronicle オラクルの価格を確かめずに使う。
オラクルは、運用が終わったときなどに更新が止まることがある。古い価格や無効な価格から貸出上限を計算すると、借り手は担保の価値より多く借りられてしまう。
`fixed.sol` は `tryReadWithAge` を使い、値が返ってきたかを確かめ、1 時間より古い価格を拒む。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/chronicle-unchecked-price/vulnerable.sol --detect chronicle-unchecked-price
slither lessons/chronicle-unchecked-price/fixed.sol --detect chronicle-unchecked-price
```

`IChronicle` はファイルの中に書いてある。detector は、インターフェースの名前と `read`、`tryReadWithAge` という関数名でこれを見分ける。

参考: [Chronicle unchecked price](https://github.com/crytic/slither/wiki/Detector-Documentation#chronicle-unchecked-price)
