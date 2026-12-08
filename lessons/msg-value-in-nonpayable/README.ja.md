# msg-value-in-nonpayable: 誰も払えない参加費

[English](README.md) | 日本語

`join()` が呼ぶ `_chargeFee()` は、`msg.value` が参加費と等しいことを求める。
しかし `join()` は `payable` ではないので、Ether を付けた呼び出しは拒否され、`msg.value` は常に 0 になる。誰も参加できない。
`fixed.sol` は `join()` に `payable` を付ける。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/msg-value-in-nonpayable/vulnerable.sol --detect msg-value-in-nonpayable
slither lessons/msg-value-in-nonpayable/fixed.sol --detect msg-value-in-nonpayable
```

solc は `payable` でない public 関数での `msg.value` をエラーにするが、`_chargeFee()` のような internal 関数では見逃す。Slither は呼び出しを外からの入口までさかのぼって調べる。

参考: [msg.value used in functions unreachable from payable entry points](https://github.com/crytic/slither/wiki/Detector-Documentation#msgvalue-in-nonpayable)
