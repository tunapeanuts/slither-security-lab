# pyth-unchecked-confidence: 価格の確かさを見ない

[English](README.md) | 日本語

Pyth の価格には `conf` という信頼区間がついていて、本当の価格が `price` からどれだけ離れうるかを表す。
取引が少ないときや相場が急に動くときは、`conf` が大きくなることがある。`maxBorrow` はそれを無視し、大きくずれているかもしれない価格で貸し出す。
`fixed.sol` は、`conf` が価格の 2% を超えるときにその価格を拒む。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/pyth-unchecked-confidence/vulnerable.sol --detect pyth-unchecked-confidence
slither lessons/pyth-unchecked-confidence/fixed.sol --detect pyth-unchecked-confidence
```

どこまでの幅を許すかはアプリケーションによる。2% は一つの例にすぎない。

参考: [Pyth unchecked confidence level](https://github.com/crytic/slither/wiki/Detector-Documentation#pyth-unchecked-confidence-level)
