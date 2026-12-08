# unindexed-event-address: 検索できないイベント

[English](README.md) | 日本語

`Deposited` は誰が預けたかを記録するが、`user` が `indexed` になっていない。
ログの絞り込みに使えるのは、indexed の引数だけだ。ある利用者の入金を探すには、財布やインデクサがすべての `Deposited` を取ってきて一件ずつ調べることになる。
`fixed.sol` は `user` を `indexed` にする。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/unindexed-event-address/vulnerable.sol --detect unindexed-event-address
slither lessons/unindexed-event-address/fixed.sol --detect unindexed-event-address
```

一つのイベントで indexed にできる引数は三つまでだ。

参考: [Unindexed event address parameters](https://github.com/crytic/slither/wiki/Detector-Documentation#unindexed-event-address-parameters)
