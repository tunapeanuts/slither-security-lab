# unimplemented-functions: エラーを消すための abstract

[English](README.md) | 日本語

`Vault` は `IVault` を継承しているが、`withdraw` がない。コンパイラは「abstract にすべき」と言い、`vulnerable.sol` はそのとおりにした。
これでコンパイルは通るが、abstract のコントラクトはデプロイできず、`withdraw` が足りないことを思い出させるものは何もない。
`fixed.sol` は `withdraw` を実装し、`abstract` を外す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/unimplemented-functions/vulnerable.sol --detect unimplemented-functions
slither lessons/unimplemented-functions/fixed.sol --detect unimplemented-functions
```

ほかのコントラクトの土台にするつもりなら、`abstract` にするのは正しい。Slither は、それを継承するコントラクトがないときに報告する。

参考: [Unimplemented functions](https://github.com/crytic/slither/wiki/Detector-Documentation#unimplemented-functions)
