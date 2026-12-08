# too-many-digits: ゼロを数える

[English](README.md) | 日本語

`DRIP` は `10000000000000000000` と書いてある。1 ether だろうか、10 ether だろうか。ゼロは 19 個なので 10 ether で、作者が意図した額の 10 倍だ。
長い数字はまちがえやすく、まちがいにも気づきにくい。
`fixed.sol` は `1 ether` と書く。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/too-many-digits/vulnerable.sol --detect too-many-digits
slither lessons/too-many-digits/fixed.sol --detect too-many-digits
```

Solidity は `1e18` や、`1_000_000` のような区切りのアンダースコアも受け付ける。

参考: [Too many digits](https://github.com/crytic/slither/wiki/Detector-Documentation#too-many-digits)
