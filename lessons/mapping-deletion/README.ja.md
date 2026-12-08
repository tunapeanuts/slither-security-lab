# mapping-deletion: delete しても mapping は空にならない

[English](README.md) | 日本語

`close` は `delete wallets[msg.sender]` で財布をリセットする。`delete` は `balance` を 0 にするが、構造体の中の mapping である `canSpend` は消せない。
持ち主があとでまた入金すると、以前に許可した相手が今も財布から使える。
`fixed.sol` は `version` という番号を持つ。`close` がそれを 1 増やすので、前の版で与えた許可は効かなくなる。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/mapping-deletion/vulnerable.sol --detect mapping-deletion
slither lessons/mapping-deletion/fixed.sol --detect mapping-deletion
```

Solidity は mapping のキーを列挙できないので、それを消す方法もない。構造体に mapping を入れるときは、このことを考えておく。

参考: [Deletion on mapping containing a structure](https://github.com/crytic/slither/wiki/Detector-Documentation#deletion-on-mapping-containing-a-structure)
