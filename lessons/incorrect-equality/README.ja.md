# incorrect-equality: 残高の厳密な比較

[English](README.md) | 日本語

`vulnerable.sol` は残高がちょうど `GOAL` になったときだけ達成とする。Ether は `selfdestruct` などで強制的に送り込めるので、残高を `GOAL` からずらされると二度と達成にならない。
`fixed.sol` は `>=` で比べる。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/incorrect-equality/vulnerable.sol --detect incorrect-equality
slither lessons/incorrect-equality/fixed.sol --detect incorrect-equality
```

残高やトークン量を `==` で比べる条件は、攻撃者が値をずらすだけで止められる。

参考: [Dangerous strict equalities](https://github.com/crytic/slither/wiki/Detector-Documentation#dangerous-strict-equalities)
