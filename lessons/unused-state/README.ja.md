# unused-state: 何も制限しない上限

[English](README.md) | 日本語

`Faucet` は `maxPerCall` を宣言しているが、それを読む関数がない。
名前からは、一回の呼び出しは 0.1 ether までに見える。実際には `drip` はいくらでも送るので、一回で蛇口を空にできる。
`fixed.sol` は `amount <= maxPerCall` を確かめる。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/unused-state/vulnerable.sol --detect unused-state
slither lessons/unused-state/fixed.sol --detect unused-state
```

使われない変数もストレージを占め、デプロイのときにガスがかかる。消すか、意図どおりに使う。

参考: [Unused state variable](https://github.com/crytic/slither/wiki/Detector-Documentation#unused-state-variable)
