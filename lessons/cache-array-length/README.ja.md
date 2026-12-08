# cache-array-length: 一周ごとに length を読む

[English](README.md) | 日本語

`isMember` のループは、一周ごとに `i < members.length` を確かめる。`members` はストレージにあるので、確かめるたびにストレージを読み直す。
ループの間に長さは変わらないので、一度読めば十分だ。
`fixed.sol` はループの前に長さをローカル変数 `count` に写す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/cache-array-length/vulnerable.sol --detect cache-array-length
slither lessons/cache-array-length/fixed.sol --detect cache-array-length
```

ループが配列を変えないときだけこうする。ループの中で push や pop をするなら、写した長さは正しくなくなる。

参考: [Cache array length](https://github.com/crytic/slither/wiki/Detector-Documentation#cache-array-length)
