# incorrect-modifier: 黙って飛ばす修飾子

[English](README.md) | 日本語

`onlyOwner` は、呼び出し元が owner のときだけ関数の本体を実行する。そうでなければ何もせず、関数は初期値を返す。
ほかの人からの呼び出しは成功し、`0` を返す。呼び出した人も、`withdraw` を呼んだコントラクトも、何も起きなかったことに気づけない。
`fixed.sol` は `require` を使うので、ほかの人からの呼び出しは revert する。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/incorrect-modifier/vulnerable.sol --detect incorrect-modifier
slither lessons/incorrect-modifier/fixed.sol --detect incorrect-modifier
```

修飾子は、どの経路でも `_` を実行するか revert するかのどちらかにする。

参考: [Incorrect modifier](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-modifier)
