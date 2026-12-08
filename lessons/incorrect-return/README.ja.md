# incorrect-return: すべてを終わらせる return

[English](README.md) | 日本語

アセンブリの `return(p, s)` は今の関数から戻るのではなく、呼び出し全体を終えてメモリの内容を返す。
`_fee` は 1000 wei 未満の入金について「手数料なし」のつもりでこれを使うので、`deposit()` はそこで止まる。Ether はコントラクトに残るが、入金した人の残高は記録されない。
`fixed.sol` は処理をアセンブリの関数に移し、`leave` で抜ける。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/incorrect-return/vulnerable.sol --detect incorrect-return
slither lessons/incorrect-return/fixed.sol --detect incorrect-return
```

`leave` はアセンブリの中で定義した関数でしか使えない。Solidity の関数から早く抜けたいなら、アセンブリのブロックを閉じて Solidity の `return` を使う。

参考: [If a `return` is incorrectly used in assembly mode.](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-return-in-assembly)
