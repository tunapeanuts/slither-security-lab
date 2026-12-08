# protected-vars: 書き込める人を Slither に伝える

[English](README.md) | 日本語

コメント `@custom:security write-protection="onlyOwner()"` は、`owner` に書き込めるのは `onlyOwner` を使う関数だけだと Slither に伝える。
`transferOwnership` は規則を守っているが、`recoverOwnership` は修飾子を付け忘れているので、誰でも自分を owner にできる。
`fixed.sol` は `recoverOwnership` に `onlyOwner` を付ける。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/protected-vars/vulnerable.sol --detect protected-vars
slither lessons/protected-vars/fixed.sol --detect protected-vars
```

この detector はコメントの付いた変数だけを調べる。規則を一度書いておけば、後から足した関数も Slither が確かめてくれる。
コンストラクタも規則の対象になるので、`owner` は宣言のところで設定している。

参考: [Detected unprotected variables](https://github.com/crytic/slither/wiki/Detector-Documentation#protected-variables)
