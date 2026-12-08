# erc20-indexed: indexed のない Transfer

[English](README.md) | 日本語

ERC-20 では、`Transfer` の `from` と `to` は `indexed` と決まっている。`vulnerable.sol` ではどちらもそうなっていない。
財布やブロックエクスプローラは、この二つで絞り込んで利用者の送金を探す。`Coin` ではそれができず、利用者の履歴が空に見える。
`fixed.sol` は両方を `indexed` にする。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/erc20-indexed/vulnerable.sol --detect erc20-indexed
slither lessons/erc20-indexed/fixed.sol --detect erc20-indexed
```

Slither は indexed の抜けを一つずつ報告するので、脆弱版では結果が 2 件出る。

参考: [Unindexed ERC20 event parameters](https://github.com/crytic/slither/wiki/Detector-Documentation#unindexed-erc20-event-parameters)
