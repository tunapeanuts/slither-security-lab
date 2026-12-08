# tautological-compare: 自分自身と比べる

[English](README.md) | 日本語

`withdraw` は `unlock` まで待つはずだが、チェックは `unlock <= unlock` になっている。値を自分自身と比べているので、いつも真になる。
預けた直後に誰でも引き出せて、ロックは何の役にも立たない。
`fixed.sol` は `unlock` を `block.timestamp` と比べる。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/tautological-compare/vulnerable.sol --detect tautological-compare
slither lessons/tautological-compare/fixed.sol --detect tautological-compare
```

ただの書き間違いで、警告なしにコンパイルが通る。detector か、早すぎる引き出しを試すテストで見つけられる。

参考: [Tautological compare](https://github.com/crytic/slither/wiki/Detector-Documentation#tautological-compare)
