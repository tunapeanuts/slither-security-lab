# domain-separator-collision: DOMAIN_SEPARATOR を隠す名前

[English](README.md) | 日本語

コントラクトは関数をセレクタで探す。セレクタは関数の形をハッシュした値の先頭 4 バイトだ。`fopwCDKKK()` のセレクタは `0x3644e515` で、`DOMAIN_SEPARATOR()` と同じになる。
permit の署名を作るために `Coin` に `DOMAIN_SEPARATOR()` を問い合わせた財布やコントラクトは、代わりに `fopwCDKKK` を実行し、このトークンとは関係のない 0 を受け取る。
名前が無害に見えるので、コードを読んでも気づきにくい。`fixed.sol` には EIP-712 のドメインを返す本物の `DOMAIN_SEPARATOR()` がある。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/domain-separator-collision/vulnerable.sol --detect domain-separator-collision
slither lessons/domain-separator-collision/fixed.sol --detect domain-separator-collision
```

Slither は、`bytes32` を返さない `DOMAIN_SEPARATOR()` も報告する。

参考: [Domain separator collision](https://github.com/crytic/slither/wiki/Detector-Documentation#domain-separator-collision)
