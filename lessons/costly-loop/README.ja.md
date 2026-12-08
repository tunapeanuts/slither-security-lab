# costly-loop: ループの中で何度も保存する

[English](README.md) | 日本語

`drop` は利用者一人ごとに `totalDropped` に足す。`totalDropped` は状態変数なので、足すたびにストレージへの書き込みが起きる。これは最も高い命令の一つだ。
リストが長いとガス代がすぐに膨らみ、呼び出しがブロックに収まらなくなることもある。
`fixed.sol` はループのあとで `amount * users.length` を一度だけ足す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/costly-loop/vulnerable.sol --detect costly-loop
slither lessons/costly-loop/fixed.sol --detect costly-loop
```

`balanceOf[users[i]]` もループの中で書き込まれるが、書き込み先が毎回違い、まとめられないので、Slither は報告しない。

参考: [Costly operations inside a loop](https://github.com/crytic/slither/wiki/Detector-Documentation#costly-operations-inside-a-loop)
