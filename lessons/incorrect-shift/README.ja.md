# incorrect-shift: シフトの引数が逆

[English](README.md) | 日本語

アセンブリの `shr(x, y)` は `y` を `x` ビット右にずらす。引数の順は直感と逆になりやすい。
`high` の `shr(packed, 128)` は数値 128 を `packed` ビットずらすので、ほとんどの場合 0 を返す。
`fixed.sol` は `shr(128, packed)` と書く。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/incorrect-shift/vulnerable.sol --detect incorrect-shift
slither lessons/incorrect-shift/fixed.sol --detect incorrect-shift
```

Slither はこの演算を `128 >> packed` と表示するので、誤りが見て取りやすい。`shl` と `sar` も同じ順に引数を取る。

参考: [The order of parameters in a shift instruction is incorrect.](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-shift-in-assembly)
