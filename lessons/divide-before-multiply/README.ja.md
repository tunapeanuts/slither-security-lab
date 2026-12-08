# divide-before-multiply: 割るのが早すぎる

[English](README.md) | 日本語

`pay` の手数料は `amount / 10_000 * FEE_BPS` で計算される。
整数の割り算は余りを捨てるので、10,000 wei 未満の支払いは手数料が 0 になり、19,999 wei の支払いも 10,000 wei と同じ手数料になる。
大きな支払いを小さく分ければ、手数料をまったく払わずに済む。
`fixed.sol` は先に掛ける: `amount * FEE_BPS / 10_000`。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/divide-before-multiply/vulnerable.sol --detect divide-before-multiply
slither lessons/divide-before-multiply/fixed.sol --detect divide-before-multiply
```

先に掛けると、非常に大きな数ではオーバーフローしうる。Solidity 0.8 では値が一周せず revert するので、起きるのは呼び出しの失敗で、誤った結果ではない。

参考: [Divide before multiply](https://github.com/crytic/slither/wiki/Detector-Documentation#divide-before-multiply)
