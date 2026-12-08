# return-bomb: 返ってくるデータが多すぎる

[English](README.md) | 日本語

`relay` はどんな `target` でも、100,000 ガスの上限をつけて呼ぶ。target が中継者のガスを使い切れないようにするためだ。
ところが Solidity は target が返したデータを必ずメモリにコピーし、その費用は上限の外で、中継者自身のガスから払われる。巨大なデータを返す target を使えば、コピーの費用が膨らんで `relay` はガス切れになり、revert する。
`fixed.sol` は戻り値の置き場を 0 にしてアセンブリで呼ぶので、何もコピーされない。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/return-bomb/vulnerable.sol --detect return-bomb
slither lessons/return-bomb/fixed.sol --detect return-bomb
```

データを捨てる `(bool success, ) = target.call(...)` でも、コピーは行われる。ExcessivelySafeCall などのライブラリも同じアセンブリの方法を使う。

参考: [Return Bomb](https://github.com/crytic/slither/wiki/Detector-Documentation#return-bomb)
