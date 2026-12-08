# arbitrary-send-erc20-permit: permit を信じすぎる

[English](README.md) | 日本語

`depositWithPermit` は `from` について `permit` を呼んでから `transferFrom(from, …)` を実行する。
`permit` を本当に実装したトークンなら、署名が `from` を守る。
しかし WETH のように `permit` がなく、どんな呼び出しも受け付ける fallback 関数を持つトークンでは、`permit` が何もせずに成功する。`Pool` に approve した人のトークンを誰でも引き出せる。
`fixed.sol` は `permit` にも `transferFrom` にも `msg.sender` を使う。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/arbitrary-send-erc20-permit/vulnerable.sol --detect arbitrary-send-erc20-permit
slither lessons/arbitrary-send-erc20-permit/fixed.sol --detect arbitrary-send-erc20-permit
```

本物の `permit` でも、メモリプールで署名を見た人が先に送れば、`vulnerable.sol` はその人の入金として記録してしまう。

参考: [transferFrom uses arbitrary from with permit](https://github.com/crytic/slither/wiki/Detector-Documentation#arbitrary-from-in-transferfrom-used-with-permit)
