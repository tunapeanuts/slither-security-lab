# var-read-using-this: 変数を読むために自分を呼ぶ

[English](README.md) | 日本語

`withdraw` は `this.owner()` を読む。`this.` をつけると、読み出しがコントラクトから自分自身への外部呼び出しになり、`owner` を直接読むよりずっと多くのガスがかかる。
結果は同じなので、この呼び出しはただの無駄だ。
`fixed.sol` は `owner` を読む。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/var-read-using-this/vulnerable.sol --detect var-read-using-this
slither lessons/var-read-using-this/fixed.sol --detect var-read-using-this
```

`this.f()` で呼ぶと、`f` の中の `msg.sender` もコントラクト自身に変わる。ゲッターなら関係ないが、ほかの関数では結果が変わることがある。

参考: [Public variable read in external context](https://github.com/crytic/slither/wiki/Detector-Documentation#public-variable-read-in-external-context)
