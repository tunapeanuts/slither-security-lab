# write-after-write: 同じ変数に二度書く

[English](README.md) | 日本語

`setFees` は `buyFee` と `sellFee` を設定するはずだが、コピーアンドペーストのミスで `buyFee` に二度書いている。
`buyFee` には売りの手数料が入り、`sellFee` は 0 のままなので、売るときの手数料がかからない。
`fixed.sol` は二つ目の値を `sellFee` に書く。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/write-after-write/vulnerable.sol --detect write-after-write
slither lessons/write-after-write/fixed.sol --detect write-after-write
```

誰も読まないうちに値が上書きされるなら、最初の書き込みは無駄だ。たいていは二行のどちらかの名前がまちがっている。

参考: [Write after write](https://github.com/crytic/slither/wiki/Detector-Documentation#write-after-write)
