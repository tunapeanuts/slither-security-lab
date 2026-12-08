# boolean-cst: || true

[English](README.md) | 日本語

`withdraw` は `msg.sender == owner || true` を確かめる。`|| true` があるので条件全体がいつも真になり、誰でも金庫を空にできる。
こういうコードは、テスト中にチェックを一時的に飛ばしたかった名残であることが多い。
`fixed.sol` は `|| true` を消す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/boolean-cst/vulnerable.sol --detect boolean-cst
slither lessons/boolean-cst/fixed.sol --detect boolean-cst
```

条件にそのまま書いた `true` や `false` は、ほとんどの場合まちがいだ。`while (true)` はよくある例外で、detector も報告しない。

参考: [Misuse of a Boolean constant](https://github.com/crytic/slither/wiki/Detector-Documentation#misuse-of-a-boolean-constant)
