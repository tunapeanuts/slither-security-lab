# events-access: 黙って変わる owner

[English](README.md) | 日本語

`setOwner` は金庫を操作できる人を変えるのに、イベントを出さない。
財布やブロックエクスプローラ、監視ツールは、変更をイベントで知る。owner の鍵が盗まれて owner を移されても、コントラクトを見張っている人に知らせが届かない。
`fixed.sol` は、前と後の owner を載せた `OwnerChanged` を出す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/events-access/vulnerable.sol --detect events-access
slither lessons/events-access/fixed.sol --detect events-access
```

この課題は missing-zero-check の修正版から始まるので、足りないのはイベントだけだ。

参考: [Missing events access control](https://github.com/crytic/slither/wiki/Detector-Documentation#missing-events-access-control)
