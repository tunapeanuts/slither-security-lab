# weak-prng: 予測できる乱数

[English](README.md) | 日本語

`vulnerable.sol` の抽選は `block.timestamp` を乱数に使う。ブロックの時刻はブロック提案者がある程度選べ、同じブロック内の他のコントラクトからも読めるので、当選者を予測・操作できる。
`fixed.sol` は、Chainlink VRF のようなオラクルが届ける検証可能な乱数で当選者を決める。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/weak-prng/vulnerable.sol --detect weak-prng
slither lessons/weak-prng/fixed.sol --detect weak-prng
```

`fixed.sol` はオラクル連携の形だけを示す。実際の VRF では、要求 ID の照合や手数料の支払いも必要になる。

参考: [Weak PRNG](https://github.com/crytic/slither/wiki/Detector-Documentation#weak-PRNG)
