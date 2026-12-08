# incorrect-exp: ^ はべき乗ではない

[English](README.md) | 日本語

`mint` は 10 の 18 乗を掛けるつもりで `10 ^ 18` と書いている。
Solidity の `^` はビットごとの XOR なので `10 ^ 18` は 24 になり、1 枚が 10¹⁸ ではなく 24 単位になる。
`fixed.sol` はべき乗の演算子 `**` を使う。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/incorrect-exp/vulnerable.sol --detect incorrect-exp
slither lessons/incorrect-exp/fixed.sol --detect incorrect-exp
```

`x ^ 0xff` のように 16 進数を使った `^` は XOR のつもりであることが多いので、Slither は報告しない。

参考: [Incorrect exponentiation](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-exponentiation)
