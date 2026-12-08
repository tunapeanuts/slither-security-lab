# unchecked-send: 消えるかもしれない返金

[English](README.md) | 日本語

`refund` は返す額を 0 にしてから `send` で支払う。
`send` は支払いに失敗しても revert せず、`false` を返す。受取人が支払いを拒むコントラクトだったり、`send` が渡す 2300 ガスでは足りなかったりすると失敗する。
このコードはその `false` を無視するので、記録は消え、Ether はコントラクトに残ったままになる。
`fixed.sol` は結果を `require` で確かめる。失敗すれば記録を 0 にした処理も元に戻る。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/unchecked-send/vulnerable.sol --detect unchecked-send
slither lessons/unchecked-send/fixed.sol --detect unchecked-send
```

入門の unchecked-lowlevel は `call` の話だった。`send` も同じように、黙って失敗する。

参考: [Unchecked Send](https://github.com/crytic/slither/wiki/Detector-Documentation#unchecked-send)
