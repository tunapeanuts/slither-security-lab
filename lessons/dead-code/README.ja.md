# dead-code: 誰も呼ばないチェック

[English](README.md) | 日本語

`Vault` には `_checkOwner` があるが、どこからも呼ばれていない。
Slither はこれを使われていないコードとして報告する。ここでの本当の問題はもっと大きく、`withdraw` が呼ぶはずだったのに呼んでいないので、誰でも引き出せる。
`fixed.sol` は `withdraw` の最初で `_checkOwner()` を呼ぶ。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/dead-code/vulnerable.sol --detect dead-code
slither lessons/dead-code/fixed.sol --detect dead-code
```

使われていないコードの多くは、消せばよいだけのものだ。消す前に、本当は何かが使うはずではなかったかを確かめる。

参考: [Dead-code](https://github.com/crytic/slither/wiki/Detector-Documentation#dead-code)
