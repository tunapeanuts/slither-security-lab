# naming-convention: Mint か mint か

[English](README.md) | 日本語

Solidity のスタイルガイドでは、関数は `mint` のような mixedCase、定数は `MAX_SUPPLY` のような UPPER_CASE で名づける。`vulnerable.sol` には `Mint` と `maxSupply` がある。
決まりに外れた名前は、コードを読みにくくする。`Mint` はコントラクトかイベントに見え、`maxSupply` は値が変わる変数に見える。
`fixed.sol` は `mint` と `MAX_SUPPLY` を使う。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/naming-convention/vulnerable.sol --detect naming-convention
slither lessons/naming-convention/fixed.sol --detect naming-convention
```

Slither は決まりに外れた名前を一つずつ報告する。ここで報告されるのは `Mint` だ。`maxSupply` は public の定数で、ゲッター関数の名前にもなるので、Slither は許している。

参考: [Conformance to Solidity naming conventions](https://github.com/crytic/slither/wiki/Detector-Documentation#conformance-to-solidity-naming-conventions)
