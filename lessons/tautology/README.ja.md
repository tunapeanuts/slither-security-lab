# tautology: いつも通るチェック

[English](README.md) | 日本語

`setPrice` は `newPrice >= 0` を確かめるが、`newPrice` は `uint256` なので負になることはない。このチェックはいつも通る。
意図は 0 を拒むことだった。価格が 0 だと `buy` は 0 で割って revert するので、誰も何も買えなくなる。
`fixed.sol` は `newPrice > 0` を確かめる。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/tautology/vulnerable.sol --detect tautology
slither lessons/tautology/fixed.sol --detect tautology
```

この detector は逆の場合も見つける。`uint8` と `256` の比較のように、決して真にならない比較だ。

参考: [Tautology or contradiction](https://github.com/crytic/slither/wiki/Detector-Documentation#tautology-or-contradiction)
