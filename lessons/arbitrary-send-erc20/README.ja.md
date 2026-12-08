# arbitrary-send-erc20: 他人のトークンを引き出せる

[English](README.md) | 日本語

`vulnerable.sol` の `deposit` は、呼び出し元が選んだ `from` から `transferFrom(from, …)` でトークンを引き出すのに、入金は `msg.sender` の残高に記録する。
`Pool` に approve した人のトークンを、誰でも自分の入金として持っていける。
`fixed.sol` は常に `msg.sender` から引き出す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/arbitrary-send-erc20/vulnerable.sol --detect arbitrary-send-erc20
slither lessons/arbitrary-send-erc20/fixed.sol --detect arbitrary-send-erc20
```

approve は上限なしで出されることが多いので、この形の関数が一つあるだけで、承認済みの財布がすべて危険にさらされる。

参考: [transferFrom uses arbitrary `from`](https://github.com/crytic/slither/wiki/Detector-Documentation#arbitrary-from-in-transferfrom)
