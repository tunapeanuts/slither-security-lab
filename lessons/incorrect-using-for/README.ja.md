# incorrect-using-for: 何も結びつけない using

[English](README.md) | 日本語

ファイルには `using Percent for uint256` と書いてあるが、`percentOf` が受け取るのは `uint128` だ。`Percent` の関数はどれも `uint256` に結びつけられないので、この行は何もしない。
作者は `Percent.percentOf(uint128(amount), 3)` と書くしかなくなり、`uint128` への変換で大きな額は黙って切り捨てられる。
`fixed.sol` は `percentOf` が `uint256` を受け取るようにし、`amount.percentOf(3)` と呼ぶ。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/incorrect-using-for/vulnerable.sol --detect incorrect-using-for
slither lessons/incorrect-using-for/fixed.sol --detect incorrect-using-for
```

Slither が調べるのは、コントラクトの外、ファイルの一番外側に書いた `using … for` だ。

参考: [Incorrect usage of using-for statement](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-usage-of-using-for-statement)
