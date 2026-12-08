# gelato-unprotected-randomness: 何度でも引き直せる抽選

[English](README.md) | 日本語

`Lottery` は Gelato VRF から乱数を受け取る。`draw` は誰でも呼べて、呼ぶたびに新しい乱数を頼み、それが新しい当選者を決める。
結果が気に入らない参加者は、自分が当たるまで何度でも `draw` を呼び直せる。
`fixed.sol` では owner だけが `draw` を呼べる。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/gelato-unprotected-randomness/vulnerable.sol --detect gelato-unprotected-randomness
slither lessons/gelato-unprotected-randomness/fixed.sol --detect gelato-unprotected-randomness
```

ファイルの中の `GelatoVRFConsumerBase` は、Gelato の本物のコントラクトを簡単にした代わりのものだ。この課題に要る部分だけを残している。

参考: [Gelato unprotected randomness](https://github.com/crytic/slither/wiki/Detector-Documentation#gelato-unprotected-randomness)
