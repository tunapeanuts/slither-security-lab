# controlled-array-length: 配列の長さを自由に決める

[English](README.md) | 日本語

solc 0.6.0 より前は、可変長配列の `length` に代入できた。
`resize` を使えば誰でも長さを `2**256 - 1` にでき、その後は `set` でどの添字にも書き込める。要素はハッシュから求めた位置に置かれるが、この長さならコントラクトのすべての保存領域に届き、`owner` も書き換えられる。
`fixed.sol` は要素を mapping と個数で管理するので、呼び出し元が長さを決めることはない。

この課題には solc 0.5.17 が必要（`solc-select install 0.5.17`）。
リポジトリのルートで、`export SOLC_VERSION=0.5.17` を一度実行してから試す。

```sh
slither lessons/controlled-array-length/vulnerable.sol --detect controlled-array-length
slither lessons/controlled-array-length/fixed.sol --detect controlled-array-length
```

solc 0.5 のコードでは Slither は `push` や `pop` も報告するので、`fixed.sol` は可変長配列そのものを使わない。

参考: [Tainted array length assignment](https://github.com/crytic/slither/wiki/Detector-Documentation#array-length-assignment)
