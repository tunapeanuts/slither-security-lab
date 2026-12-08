# constant-function-state: 書き込む view

[English](README.md) | 日本語

`latestPrice` は `view` と宣言されているのに `reads` を増やす。solc 0.4 はこれを警告するだけだ。
solc 0.5.0 以降、`view` 関数の呼び出しには `STATICCALL` が使われ、書き込みがあると revert する。新しいコンパイラで作ったコントラクトが `view` のインターフェースで価格を読むと、必ず失敗する。
`fixed.sol` は、実際に状態を変える関数なので `view` を外す。

この課題には solc 0.4.26 が必要（`solc-select install 0.4.26`）。
リポジトリのルートで、`export SOLC_VERSION=0.4.26` を一度実行してから試す。

```sh
slither lessons/constant-function-state/vulnerable.sol --detect constant-function-state
slither lessons/constant-function-state/fixed.sol --detect constant-function-state
```

solc 0.5.0 以降のコンパイラは脆弱版のコードを拒むので、この課題は solc 0.4.26 を使う。

参考: [Constant functions changing the state](https://github.com/crytic/slither/wiki/Detector-Documentation#constant-functions-changing-the-state)
