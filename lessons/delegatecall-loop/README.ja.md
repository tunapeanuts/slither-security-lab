# delegatecall-loop: multicall で msg.value を使い回す

[English](README.md) | 日本語

`multicall` は `payable` で、各呼び出しを `delegatecall` で実行するので、どの呼び出しにも同じ `msg.value` が見える。
リストに `deposit()` を 10 回入れると、1 ether が 10 回記録される。
`fixed.sol` は `multicall` を `payable` でなくする。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/delegatecall-loop/vulnerable.sol --detect delegatecall-loop
slither lessons/delegatecall-loop/fixed.sol --detect delegatecall-loop
```

`delegatecall` は元の `msg.sender` と `msg.value` を引き継ぐ。multicall が便利なのも、Ether と組み合わせると危ないのも、この性質による。

参考: [Payable functions using `delegatecall` inside a loop](https://github.com/crytic/slither/wiki/Detector-Documentation/#payable-functions-using-delegatecall-inside-a-loop)
