# variable-scope: ブロックの外で使われる変数

[English](README.md) | 日本語

`extra` は `if` のブロックの中で宣言されているのに、ブロックのあとで使われている。
solc 0.4 では、変数はどこで宣言しても関数全体から見える。`bonus` が false のときは宣言に届かず、`extra` は 0 になる。結果はたまたま正しいが、そこには `extra` がないように読めるコードで、本当のまちがいを隠してしまう。
`fixed.sol` は `if` の前で `extra` を宣言する。

この課題には solc 0.4.26 が必要（`solc-select install 0.4.26`）。
リポジトリのルートで、`export SOLC_VERSION=0.4.26` を一度実行してから試す。

```sh
slither lessons/variable-scope/vulnerable.sol --detect variable-scope
slither lessons/variable-scope/fixed.sol --detect variable-scope
```

solc 0.5.0 以降、変数は宣言したブロックの中でしか見えず、このコードはコンパイルできない。この課題は solc 0.4.26 を使う。

参考: [Pre-declaration usage of local variables](https://github.com/crytic/slither/wiki/Detector-Documentation#pre-declaration-usage-of-local-variables)
