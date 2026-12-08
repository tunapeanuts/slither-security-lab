# shadowing-state: 二人の owner

[English](README.md) | 日本語

`Safe` は自分の `owner` を宣言していて、`Owned` の `owner` を隠している。
`transferOwnership` が書き込むのは `Safe.owner` だが、`onlyOwner` が確かめるのは `Owned.owner` のまま。owner を移したように見え、public の `owner()` も新しい owner を返すのに、`withdraw` は元の owner が使い続ける。
`fixed.sol` は二つ目の宣言を消す。

この課題には solc 0.5.17 が必要（`solc-select install 0.5.17`）。
リポジトリのルートで、`export SOLC_VERSION=0.5.17` を一度実行してから試す。

```sh
slither lessons/shadowing-state/vulnerable.sol --detect shadowing-state
slither lessons/shadowing-state/fixed.sol --detect shadowing-state
```

solc 0.6.0 以降では、継承した状態変数と同じ名前の宣言はエラーになる。この課題は Slither が今も調べる古い挙動を見るため、solc 0.5.17 を使う。

参考: [State variables shadowing](https://github.com/crytic/slither/wiki/Detector-Documentation#state-variable-shadowing)
