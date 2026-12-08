# events-maths: 黙って変わる手数料

[English](README.md) | 日本語

`setFee` はすべての取引にかかる手数料を変えるのに、イベントを出さない。
利用者や画面は手数料が上がったことに気づきにくく、思っていなかった条件で取引を続けてしまう。
`fixed.sol` は、前と後の手数料を載せた `FeeChanged` を出す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/events-maths/vulnerable.sol --detect events-maths
slither lessons/events-maths/fixed.sol --detect events-maths
```

events-access は誰が操作できるかの話で、events-maths は計算に使う数値の話だ。どちらも、変更を人が追えるようにイベントを使う。

参考: [Missing events arithmetic](https://github.com/crytic/slither/wiki/Detector-Documentation#missing-events-arithmetic)
