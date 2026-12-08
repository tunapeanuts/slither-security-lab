# external-function: external で済むのに public

[English](README.md) | 日本語

`drop` は `public` で、`address[] memory users` を受け取る。コントラクトの中から呼ぶところはない。
solc 0.6.8 までは、`public` の関数は配列の引数を呼び出しデータからメモリにコピーする必要があり、要素ごとにガスがかかった。`external` の関数なら `calldata` のまま読める。
`fixed.sol` は `drop` を `external` に、`users` を `calldata` にする。

この課題には solc 0.5.17 が必要（`solc-select install 0.5.17`）。
リポジトリのルートで、`export SOLC_VERSION=0.5.17` を一度実行してから試す。

```sh
slither lessons/external-function/vulnerable.sol --detect external-function
slither lessons/external-function/fixed.sol --detect external-function
```

solc 0.6.9 からは `public` の関数も `calldata` の引数を取れるので、Slither がこれを調べるのは古いコンパイラのときだけだ。この課題は solc 0.5.17 を使う。

参考: [Public function that could be declared external](https://github.com/crytic/slither/wiki/Detector-Documentation#public-function-that-could-be-declared-external)
