# encode-packed-collision: 二つの名前、同じハッシュ

[English](README.md) | 日本語

`register` は `abi.encodePacked(first, last)` のハッシュを id にする。
packed エンコードは文字列をそのままつなぐので、("ab", "c") と ("a", "bc") は同じバイト列、同じ id になる。区切りの位置だけが違う名前を先に登録されると、自分の名前を登録できなくなる。
`fixed.sol` は各文字列の長さも記録する `abi.encode` を使う。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/encode-packed-collision/vulnerable.sol --detect encode-packed-collision
slither lessons/encode-packed-collision/fixed.sol --detect encode-packed-collision
```

問題になるのは `string`、`bytes`、配列のような可変長の引数が二つ以上あるとき。一つだけなら、`abi.encodePacked` でもこの形の衝突は起きない。

参考: [ABI encodePacked Collision](https://github.com/crytic/slither/wiki/Detector-Documentation#abi-encodePacked-collision)
