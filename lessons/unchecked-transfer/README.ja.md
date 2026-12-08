# unchecked-transfer: トークン送金の戻り値

[English](README.md) | 日本語

ERC20 の `transfer` は失敗を `false` で返すトークンがある。`vulnerable.sol` は戻り値を捨てるので、送金に失敗してもクレジットだけが消える。
`fixed.sol` は `require` で戻り値を確かめる。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/unchecked-transfer/vulnerable.sol --detect unchecked-transfer
slither lessons/unchecked-transfer/fixed.sol --detect unchecked-transfer
```

戻り値を返さない古いトークンもあるため、実際には OpenZeppelin の `SafeERC20` を使うことが多い。

参考: [Unchecked tokens transfer](https://github.com/crytic/slither/wiki/Detector-Documentation#unchecked-transfer)
