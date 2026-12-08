# pyth-unchecked-publishtime: ずっと前の価格

[English](README.md) | 日本語

`getPriceUnsafe` は、Pyth が保存している最後の価格を、どれだけ古くても返す。
`maxBorrow` は `publishTime` を見ないので、何時間も何日も前の価格で借りられる額が決まってしまう。
`fixed.sol` は 60 秒より古い価格を拒む。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/pyth-unchecked-publishtime/vulnerable.sol --detect pyth-unchecked-publishtime
slither lessons/pyth-unchecked-publishtime/fixed.sol --detect pyth-unchecked-publishtime
```

pyth-deprecated-functions の課題で使った `getPriceNoOlderThan` を使えば、同じチェックを Pyth がしてくれる。

参考: [Pyth unchecked publishTime](https://github.com/crytic/slither/wiki/Detector-Documentation#pyth-unchecked-publishtime)
