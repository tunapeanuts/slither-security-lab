# out-of-order-retryable: L2 への二通の伝言

[English](README.md) | 日本語

Arbitrum では、L1 のコントラクトは retryable ticket という形で L2 に処理を送る。チケットはそれぞれ独立に実行され、一つが失敗してほかが成功することがある。失敗したチケットはあとでやり直せるので、順番も保証されない。
`exit` は `claimRewards`、`unstake` の順に二枚のチケットを送る。ガス不足などで `claimRewards` が失敗し `unstake` が成功すると、報酬はもう存在しないステークをもとに計算され、失われる。
`fixed.sol` は `claimAndUnstake` を呼ぶチケットを一枚だけ送り、L2 で二つの処理を順に行う。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/out-of-order-retryable/vulnerable.sol --detect out-of-order-retryable
slither lessons/out-of-order-retryable/fixed.sol --detect out-of-order-retryable
```

Arbitrum の `IInbox` はファイルの中に書いてある。detector は `createRetryableTicket` という関数名でこれを見分ける。

参考: [Out-of-order retryable transactions](https://github.com/crytic/slither/wiki/Detector-Documentation#out-of-order-retryable-transactions)
