# locked-ether: 引き出せない Ether

[English](README.md) | 日本語

`vulnerable.sol` の `DonationBox` は Ether を受け取れるが、送り出す関数がない。集まった寄付は永遠に取り出せない。
`fixed.sol` は `owner` が引き出す `withdraw()` を加える。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/locked-ether/vulnerable.sol --detect locked-ether
slither lessons/locked-ether/fixed.sol --detect locked-ether
```

アップグレードできないコントラクトでは、デプロイ後に引き出し機能を足せない。

参考: [Contracts that lock Ether](https://github.com/crytic/slither/wiki/Detector-Documentation#contracts-that-lock-ether)
