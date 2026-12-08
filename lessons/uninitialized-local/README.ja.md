# uninitialized-local: 0 のままの変数

[English](README.md) | 日本語

`pay` は給料を `to` に送る。`to` が設定されるのは、従業員が受け取り先を登録していたときだけだ。
それ以外では `to` は初期値の `address(0)` のままになり、Ether はそこへ送られて二度と戻らない。
`fixed.sol` は `to` を従業員本人のアドレスで始める。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/uninitialized-local/vulnerable.sol --detect uninitialized-local
slither lessons/uninitialized-local/fixed.sol --detect uninitialized-local
```

Solidity は値を入れていないローカル変数を 0 にする。エラーにならずにコンパイルできるので、入れ忘れに気づきにくい。

参考: [Uninitialized local variables](https://github.com/crytic/slither/wiki/Detector-Documentation#uninitialized-local-variables)
