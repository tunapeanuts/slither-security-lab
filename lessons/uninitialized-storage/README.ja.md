# uninitialized-storage: スロット 0 を指すポインタ

[English](README.md) | 日本語

solc 0.4 では、`memory` を付けずに宣言したローカルの構造体は storage へのポインタになり、初期化しなければスロット 0 を指す。
`register` はそこに `record.name` を書いて `unlocked` を上書きするので、最後のバイトが 0 でない `name` を渡せばロックが外れる。
`fixed.sol` は `record` を `memory` で宣言する。

この課題には solc 0.4.26 が必要（`solc-select install 0.4.26`）。
リポジトリのルートで、`export SOLC_VERSION=0.4.26` を一度実行してから試す。

```sh
slither lessons/uninitialized-storage/vulnerable.sol --detect uninitialized-storage
slither lessons/uninitialized-storage/fixed.sol --detect uninitialized-storage
```

solc 0.5.0 以降は、初期化しない storage ポインタはコンパイルエラーになる。そのためこの課題は solc 0.4.26 を使う。

参考: [Uninitialized storage variables](https://github.com/crytic/slither/wiki/Detector-Documentation#uninitialized-storage-variables)
