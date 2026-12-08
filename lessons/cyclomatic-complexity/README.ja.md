# cyclomatic-complexity: 分かれ道が多すぎる

[English](README.md) | 日本語

`cost` は 13 通りの独立した経路で価格を決める。地域ごと、重さの段階ごと、速達かどうかで枝分かれする。
循環的複雑度はこの経路の数を数える。11 を超えると関数は読みにくく、全部を試すテストも難しくなり、誰も試さなかった経路にバグが隠れる。
`fixed.sol` は `cost` を `zonePrice` と `weightSurcharge` に分け、地域の価格には表を使う。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/cyclomatic-complexity/vulnerable.sol --detect cyclomatic-complexity
slither lessons/cyclomatic-complexity/fixed.sol --detect cyclomatic-complexity
```

11 は Slither のしきい値だ。単純と複雑の境目がはっきり決まっているわけではないが、長い関数を分けるとたいてい良くなる。

参考: [Cyclomatic complexity](https://github.com/crytic/slither/wiki/Detector-Documentation#cyclomatic-complexity)
