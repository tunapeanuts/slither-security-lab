# array-by-reference: コピーを消している

[English](README.md) | 日本語

`reset()` は `scores` を `clear` に渡すが、`clear` の引数は `memory` の配列。
storage の配列を `memory` の引数に渡すとコピーが作られるので、`clear` はコピーを 0 にするだけで、保存された得点は残る。
`fixed.sol` は引数を `storage` にして、保存された配列そのものを書き換える。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/array-by-reference/vulnerable.sol --detect array-by-reference
slither lessons/array-by-reference/fixed.sol --detect array-by-reference
```

失敗もせず、警告も出ない。関数が何もしないだけなので、revert しないことしか確かめないテストでは見落としやすい。

参考: [Modifying storage array by value](https://github.com/crytic/slither/wiki/Detector-Documentation#modifying-storage-array-by-value)
