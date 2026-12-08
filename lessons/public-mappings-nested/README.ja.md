# public-mappings-nested: 信用できない getter

[English](README.md) | 日本語

`listings` は、構造体を含む構造体の public mapping。
solc 0.5 より前は、こうした mapping に solc が作る getter が[誤った値](https://github.com/ethereum/solidity/issues/5520)を返すことがあり、呼び出し側が誤った価格を読むおそれがある。
`fixed.sol` は mapping を internal にして、各フィールドを明示して返す `listing()` を加える。

この課題には solc 0.4.26 が必要（`solc-select install 0.4.26`）。
リポジトリのルートで、`export SOLC_VERSION=0.4.26` を一度実行してから試す。

```sh
slither lessons/public-mappings-nested/vulnerable.sol --detect public-mappings-nested
slither lessons/public-mappings-nested/fixed.sol --detect public-mappings-nested
```

solc 0.5 以降に上げても直る。この課題はコードでの直し方を見るため、solc 0.4.26 のままにしている。

参考: [Public mappings with nested variables](https://github.com/crytic/slither/wiki/Detector-Documentation#public-mappings-with-nested-variables)
