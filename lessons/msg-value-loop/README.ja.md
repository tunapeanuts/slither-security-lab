# msg-value-loop: msg.value を何度も数える

[English](README.md) | 日本語

`giveAll` はループの中で、友人それぞれの credit に `msg.value` を足す。
1 ether を送って 10 個のアドレスを渡すと 10 ether 分の credit が記録され、友人たちは他人が預けたお金からそれを引き出せる。
`fixed.sol` は友人ごとの金額を受け取り、その合計が `msg.value` と一致するか確かめる。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/msg-value-loop/vulnerable.sol --detect msg-value-loop
slither lessons/msg-value-loop/fixed.sol --detect msg-value-loop
```

`msg.value` は呼び出しの間ずっと同じ値で、何度読んでも減らない。

参考: [msg.value inside a loop](https://github.com/crytic/slither/wiki/Detector-Documentation/#msgvalue-inside-a-loop)
