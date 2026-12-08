# unused-return: 結果を見ていない

[English](README.md) | 日本語

`sell` は `pool` に交換を頼むが、実際に受け取った量 `amountOut` を見ていない。
交換の直前に価格が動くと、たとえば誰かがわざと先回りして取引すると、売り手の受け取りはずっと少なくなる。それでもコントラクトは気づかない。
`fixed.sol` は `amountOut` を読み、売り手が指定した `minOut` より少なければ revert する。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/unused-return/vulnerable.sol --detect unused-return
slither lessons/unused-return/fixed.sol --detect unused-return
```

関数が値を返すなら、それはたいてい呼び出し側が確かめるべきものだ。無視してよいことはまれだ。

参考: [Unused return](https://github.com/crytic/slither/wiki/Detector-Documentation#unused-return)
