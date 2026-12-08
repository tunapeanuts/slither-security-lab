# missing-zero-check: 誰でもない相手に金庫を渡す

[English](README.md) | 日本語

`setOwner` は `address(0)` を含め、どんなアドレスでも受け付ける。
ゼロアドレスは、変数が空のままのスクリプトなどから、うっかり送ってしまいやすい。`address(0)` の鍵は誰も持っていないので、その呼び出しのあとは誰も引き出せず、Ether は永久に閉じ込められる。
`fixed.sol` は `address(0)` を拒む。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/missing-zero-check/vulnerable.sol --detect missing-zero-check
slither lessons/missing-zero-check/fixed.sol --detect missing-zero-check
```

ゼロのチェックでは、ゼロでない誤ったアドレスは防げない。owner の移転なら、新しい owner が受け入れて初めて完了する二段階の方式がさらに安全だ。

参考: [Missing zero address validation](https://github.com/crytic/slither/wiki/Detector-Documentation#missing-zero-address-validation)
