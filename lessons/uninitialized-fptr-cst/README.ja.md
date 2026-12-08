# uninitialized-fptr-cst: 早すぎる関数ポインタの呼び出し

[English](README.md) | 日本語

コンストラクタは、`rule` に `doubled` を入れる前に `rule` を呼ぶ。
solc 0.4.5 から 0.4.25 と、0.5.0 から 0.5.8 では、コンストラクタの中で値を入れていない内部の関数ポインタを呼んでも、必ず revert するとは限らない。思わぬコードに飛ぶことがあり、`limit` にどんな値が入るかわからない。
`fixed.sol` は先に `rule` に値を入れ、そのあとで呼ぶ。

この課題には solc 0.4.22 が必要（`solc-select install 0.4.22`）。
リポジトリのルートで、`export SOLC_VERSION=0.4.22` を一度実行してから試す。

```sh
slither lessons/uninitialized-fptr-cst/vulnerable.sol --detect uninitialized-fptr-cst
slither lessons/uninitialized-fptr-cst/fixed.sol --detect uninitialized-fptr-cst
```

これは solc 0.4.26 と 0.5.9 で直ったコンパイラのバグだ。この課題は、二つのファイルとも、まだバグのある solc 0.4.22 を使う。

参考: [Uninitialized function pointers in constructors](https://github.com/crytic/slither/wiki/Detector-Documentation#uninitialized-function-pointers-in-constructors)
