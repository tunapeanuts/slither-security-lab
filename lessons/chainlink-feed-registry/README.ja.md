# chainlink-feed-registry: メインネットにしかないレジストリ

[English](README.md) | 日本語

`Pricing` は Chainlink の Feed Registry を通して価格を読む。
Feed Registry は Ethereum のメインネットにしかない。ほかのチェーンにデプロイすると、呼び出すレジストリがなく、価格を取得できない。
`fixed.sol` は `AggregatorV3Interface` で価格フィードを直接読む。こちらは Chainlink が対応するどのチェーンでも使える。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/chainlink-feed-registry/vulnerable.sol --detect chainlink-feed-registry
slither lessons/chainlink-feed-registry/fixed.sol --detect chainlink-feed-registry
```

`FeedRegistryInterface` はファイルの中に書いてある。detector はインターフェースの名前でこれを見分ける。

参考: [Chainlink Feed Registry usage](https://github.com/crytic/slither/wiki/Detector-Documentation#chainlink-feed-registry-usage)
