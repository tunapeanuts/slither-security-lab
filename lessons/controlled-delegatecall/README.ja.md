# controlled-delegatecall: delegatecall の実行先

[English](README.md) | 日本語

`delegatecall` は呼び出した側のストレージを使って、別のコントラクトのコードを実行する。
`vulnerable.sol` は呼び出し元から `target` と実行データを受け取るため、委譲先を外部から選べる。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/controlled-delegatecall/vulnerable.sol --detect controlled-delegatecall
slither lessons/controlled-delegatecall/fixed.sol --detect controlled-delegatecall
```

`fixed.sol` は信頼する呼び先を構築時に決め、通常の `call` を使う。
`call` は呼び先自身のストレージを使うので、`delegatecall` から置き換えると動作も変わる。
この差をコード上で確認する。

参考: [Controlled Delegatecall](https://github.com/crytic/slither/wiki/Detector-Documentation#controlled-delegatecall)
