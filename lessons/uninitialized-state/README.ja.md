# uninitialized-state: 設定されない送金先

[English](README.md) | 日本語

`treasury` はどこでも代入されないので `address(0)` のまま。
`sweep()` は集めた Ether をすべてそのアドレスに送り、二度と取り戻せない。
`fixed.sol` はコンストラクタで `treasury` を設定する。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/uninitialized-state/vulnerable.sol --detect uninitialized-state
slither lessons/uninitialized-state/fixed.sol --detect uninitialized-state
```

Solidity ではどの型も 0 から始まるので、一度も設定されない変数があってもコンパイラは何も言わない。

参考: [Uninitialized state variables](https://github.com/crytic/slither/wiki/Detector-Documentation#uninitialized-state-variables)
