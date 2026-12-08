# return-leave: 二つの値の返し方を間違える

[English](README.md) | 日本語

`_order` は `lo` と `hi` を設定した後、それらをメモリに書いて `return(0, 64)` で返そうとしている。
この `return` は呼び出し全体を終えるので、`width()` の引き算は実行されない。返るのは二つの数をエンコードしたもので、一つの数を待つ呼び出し側は最初の値、つまり小さいほうを読む。
`fixed.sol` は `mstore` と `return` の行を消す。名前付きの戻り値 `lo` と `hi` がそのまま返る。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/return-leave/vulnerable.sol --detect return-leave
slither lessons/return-leave/fixed.sol --detect return-leave
```

この detector は、戻り値が二つでアセンブリを含む internal 関数を調べる。同じ種類の `return` を呼び出し側から見つけるのが `incorrect-return`。

参考: [If a `return` is used instead of a `leave`.](https://github.com/crytic/slither/wiki/Detector-Documentation#return-instead-of-leave-in-assembly)
