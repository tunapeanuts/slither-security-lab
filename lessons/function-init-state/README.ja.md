# function-init-state: 早すぎる手数料の計算

[English](README.md) | 日本語

`fee` は `defaultFee()` で初期化され、`defaultFee()` は `price` を読む。
状態変数は宣言した順に初期化される。`fee` を設定する時点では `price` はまだ 0 なので、`fee` は 1 ether の 1% ではなく 0 になる。
`fixed.sol` は、すべての状態変数に初期値が入ったあとで、コンストラクタの中で `fee` を設定する。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/function-init-state/vulnerable.sol --detect function-init-state
slither lessons/function-init-state/fixed.sol --detect function-init-state
```

状態変数を定数や数値そのもので初期化するのは問題ない。危ないのは、関数やほかの状態変数を使う場合だ。

参考: [Function Initializing State](https://github.com/crytic/slither/wiki/Detector-Documentation#function-initializing-state)
