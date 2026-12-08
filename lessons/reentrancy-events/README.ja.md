# reentrancy-events: 順番の狂うイベント

[English](README.md) | 日本語

`claim` はトークンを送ったあとで `Claimed` を出す。
トークンが受取人を呼び出し、受取人がさらにイベントを起こすと、それらは `Claimed` より先に記録される。イベントの順番から履歴を組み立てるオフチェーンのツールは、まちがった状況を見ることになる。
`fixed.sol` は送金の前に `Claimed` を出す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/reentrancy-events/vulnerable.sol --detect reentrancy-events
slither lessons/reentrancy-events/fixed.sol --detect reentrancy-events
```

これは reentrancy-benign のカウンタを直したあとの形で、呼び出しのあとに残っているのはイベントだけだ。

参考: [Reentrancy vulnerabilities](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities-4)
