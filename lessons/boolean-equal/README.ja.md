# boolean-equal: == false

[English](README.md) | 日本語

`buy` は `paused == false` を確かめる。`bool` を `true` や `false` と比べても、そのまま使うのと結果は同じなので、`!paused` のほうが簡潔に同じことを言える。
コードは動くが、余計な比較は条件を読みにくくし、`= false` のような打ち間違いにも気づきにくくする。
`fixed.sol` は `!paused` を使う。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/boolean-equal/vulnerable.sol --detect boolean-equal
slither lessons/boolean-equal/fixed.sol --detect boolean-equal
```

Informational の結果は、読みやすさや書き方の話だ。それだけでバグというわけではない。

参考: [Boolean equality](https://github.com/crytic/slither/wiki/Detector-Documentation#boolean-equality)
