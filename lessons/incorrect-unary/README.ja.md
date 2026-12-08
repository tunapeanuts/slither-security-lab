# incorrect-unary: += のつもりの =+

[English](README.md) | 日本語

`addPoints` は `amount` を足すつもりだったが、`=+` と書いてある。Solidity はこれを `= +amount`、つまり「プラスの `amount` を代入」と読む。
ポイントは足されず、呼ぶたびに `amount` で置き換えられる。
`fixed.sol` は `+=` を使う。

この課題には solc 0.4.26 が必要（`solc-select install 0.4.26`）。
リポジトリのルートで、`export SOLC_VERSION=0.4.26` を一度実行してから試す。

```sh
slither lessons/incorrect-unary/vulnerable.sol --detect incorrect-unary
slither lessons/incorrect-unary/fixed.sol --detect incorrect-unary
```

solc 0.5.0 以降は単項の `+` がエラーになるので、この書き間違いはもうコンパイルできない。この課題は solc 0.4.26 を使う。

参考: [Dangerous unary expressions](https://github.com/crytic/slither/wiki/Detector-Documentation#dangerous-unary-expressions)
