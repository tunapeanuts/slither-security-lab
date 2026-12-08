# redundant-statements: deadline;

[English](README.md) | 日本語

`swap` は `deadline` を受け取るが、それを使っているのは何もしない `deadline;` の一行だけだ。コンパイラの「使われていない引数」の警告を黙らせるためによく使われる書き方だ。
呼び出す人は、期限を過ぎれば交換は失敗すると思っている。実際には失敗しないので、メモリプールで待たされた取引が、ずっとあとに悪い価格で実行されうる。
`fixed.sol` は `block.timestamp <= deadline` を確かめる。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/redundant-statements/vulnerable.sol --detect redundant-statements
slither lessons/redundant-statements/fixed.sol --detect redundant-statements
```

効果のない文は、たいてい何かの名残だ。ここでは、書かれなかったチェックを隠している。

参考: [Redundant Statements](https://github.com/crytic/slither/wiki/Detector-Documentation#redundant-statements)
