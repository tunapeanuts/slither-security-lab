# reentrancy-no-eth: Ether を使わない再入

[English](README.md) | 日本語

`vulnerable.sol` の `withdraw` は、先にトークンを送り、そのあとで残高を 0 にする。
ERC-777 の `tokensReceived` フックのように、`transfer` の途中で受取人を呼び出すトークンがある。受取人はそこで、残高がまだ変わっていない状態の `withdraw` をもう一度呼べるので、同じ額を何度も引き出せる。
`fixed.sol` は送金の前に残高を 0 にする。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/reentrancy-no-eth/vulnerable.sol --detect reentrancy-no-eth
slither lessons/reentrancy-no-eth/fixed.sol --detect reentrancy-no-eth
```

再入に Ether は要らない。外部呼び出しはどれも、制御を他人に渡しうる。入門の reentrancy-eth と同じ形だ。

参考: [Reentrancy vulnerabilities](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities-2)
