# optimism-deprecation: 引退した Optimism のコントラクト

[English](README.md) | 日本語

Optimism では、システムのコントラクトが決まったアドレスに置かれている。`Snapshot` は `0x42…13` にある `L1BlockNumber` から L1 のブロック番号を読む。
Optimism は `L1BlockNumber` を非推奨にした。非推奨のシステムコントラクトは、保守されなくなったり、あとのアップグレードで取り除かれたりすることがある。
`fixed.sol` は、Optimism が代わりに勧める `0x42…15` の `L1Block` を使う。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/optimism-deprecation/vulnerable.sol --detect optimism-deprecation
slither lessons/optimism-deprecation/fixed.sol --detect optimism-deprecation
```

detector はこれらのコントラクトを定数のアドレスで見分けるので、ファイルの中のインターフェースの名前は何でもよい。

参考: [Optimism deprecated predeploy or function](https://github.com/crytic/slither/wiki/Detector-Documentation#optimism-deprecated-predeploy-or-function)
