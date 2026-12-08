# erc721-interface: ERC-20 に見える NFT

[English](README.md) | 日本語

ERC-721 では `approve` と `transferFrom` は何も返さないと決まっている。`vulnerable.sol` では、ERC-20 から写したように、どちらも `bool` を返す。
`transferFrom(address,address,uint256)` は ERC-20 と ERC-721 で同じセレクタになる。`transferFrom` が `true` を返すかどうかで二つを見分けるコントラクトは、`Art` を ERC-20 トークンとして扱い、トークン ID を数量として扱ってしまう。
`fixed.sol` は戻り値を消す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/erc721-interface/vulnerable.sol --detect erc721-interface
slither lessons/erc721-interface/fixed.sol --detect erc721-interface
```

Slither は標準と合わない関数ごとに報告するので、脆弱版では結果が 2 件出る。

参考: [Incorrect erc721 interface](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-erc721-interface)
