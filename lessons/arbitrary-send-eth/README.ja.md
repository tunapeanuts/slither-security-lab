# arbitrary-send-eth: 任意の送金先

[English](README.md) | 日本語

`vulnerable.sol` では、誰でも `recipient` に任意のアドレスを渡し、コントラクトの残高を送れる。
`fixed.sol` は送金先を `owner` に固定し、呼び出し元も `owner` に制限する。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/arbitrary-send-eth/vulnerable.sol --detect arbitrary-send-eth
slither lessons/arbitrary-send-eth/fixed.sol --detect arbitrary-send-eth
```

警告が消えても、送金機能全体の安全性まで証明されたわけではない。

参考: [Functions that send Ether to arbitrary destinations](https://github.com/crytic/slither/wiki/Detector-Documentation#functions-that-send-ether-to-arbitrary-destinations)
