# multiple-constructors: 二つのコンストラクタ

[English](README.md) | 日本語

solc 0.4.22 は `constructor` キーワードを導入したが、コントラクトと同じ名前の関数も引き続きコンストラクタとして扱った。
`Token` には両方がある。実行されるのは先に書かれた `constructor()` だけなので、`Token()` でしか設定しない `totalSupply` は 0 のまま。
`fixed.sol` は `constructor` を一つにまとめ、両方の値を設定する。

この課題には solc 0.4.22 が必要（`solc-select install 0.4.22`）。
リポジトリのルートで、`export SOLC_VERSION=0.4.22` を一度実行してから試す。

```sh
slither lessons/multiple-constructors/vulnerable.sol --detect multiple-constructors
slither lessons/multiple-constructors/fixed.sol --detect multiple-constructors
```

これより後のコンパイラは両方あるコントラクトをエラーにするので、この課題には solc 0.4.22 がちょうど必要になる。

参考: [Multiple constructor schemes](https://github.com/crytic/slither/wiki/Detector-Documentation#multiple-constructor-schemes)
