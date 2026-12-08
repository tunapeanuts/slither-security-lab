# suicidal: 誰でも壊せるコントラクト

[English](README.md) | 日本語

`vulnerable.sol` の `close()` は呼び出し元を確かめずに `selfdestruct` を実行するので、誰でもコントラクトを消して残高を持ち出せる。
`fixed.sol` は呼び出し元を `owner` に限り、残高の送り先も `owner` に固定する。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/suicidal/vulnerable.sol --detect suicidal
slither lessons/suicidal/fixed.sol --detect suicidal
```

solc 0.8.18 以降は `selfdestruct` に非推奨の警告を出す。Cancun アップグレード（EIP-6780）以降はコードが消えない場合もあるが、残高を任意の相手に送れる危険は変わらない。

参考: [Functions allowing anyone to destruct the contract](https://github.com/crytic/slither/wiki/Detector-Documentation#suicidal)
