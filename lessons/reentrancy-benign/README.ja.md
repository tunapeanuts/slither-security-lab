# reentrancy-benign: 遅れて更新されるカウンタ

[English](README.md) | 日本語

`claim` は報酬を送ってから `claims` を増やす。
`rewardOf` は送金の前に 0 にしているので、報酬そのものは安全だ。ただ、受取人を呼び出すトークンなら、`claims` が古い値のうちに受取人がコードを実行でき、その時点で `claims` を読むものはまちがった数を受け取る。
`fixed.sol` は送金の前に `claims` を増やす。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/reentrancy-benign/vulnerable.sol --detect reentrancy-benign
slither lessons/reentrancy-benign/fixed.sol --detect reentrancy-benign
```

Slither がこれを benign（害が少ない）と呼ぶのは、資金を盗む道が見つからなかったからだ。直し方はほかの再入の detector と同じで、外部呼び出しの前に状態を更新する。

参考: [Reentrancy vulnerabilities](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities-3)
