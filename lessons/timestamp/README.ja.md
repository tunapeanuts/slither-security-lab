# timestamp: 30 秒の窓

[English](README.md) | 日本語

`vulnerable.sol` のセールは、`block.timestamp` で測って 30 秒だけ開く。
タイムスタンプは、制限の中でブロックの作り手が決める。これほど短い窓では、その決め方で誰の購入が間に合うかが変わりうる。
`fixed.sol` は窓を `block.number` でブロック数として測る。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/timestamp/vulnerable.sol --detect timestamp
slither lessons/timestamp/fixed.sol --detect timestamp
```

Slither は `block.timestamp` を使う比較をすべて報告する。数日先の期限なら数秒の差はまず問題にならないので、この detector の結果には、そのままでよいものも多い。

参考: [Block timestamp](https://github.com/crytic/slither/wiki/Detector-Documentation#block-timestamp)
