# unprotected-upgrade: 誰でも乗っ取れる実装コントラクト

[English](README.md) | 日本語

`Wallet` はプロキシの裏で動かす前提で、`initialize` で初期化する。
実装コントラクトそのものの `initialize` は誰も呼ばないので、誰でもそこで呼んで `owner` になり、`execute` から `selfdestruct` するコードを `delegatecall` できる。そうなると、この実装を指すプロキシがすべて動かなくなる。
`fixed.sol` はコンストラクタで `_disableInitializers()` を呼び、実装コントラクトを初期化できなくする。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/unprotected-upgrade/vulnerable.sol --detect unprotected-upgrade
slither lessons/unprotected-upgrade/fixed.sol --detect unprotected-upgrade
```

ここの `Initializable` は、OpenZeppelin の同名コントラクトを簡単にした代用品。Slither は `initializer` 修飾子と `_disableInitializers()` の呼び出しを手がかりにする。
Cancun アップグレード（EIP-6780）以降、`selfdestruct` でもたいていコードは消えないが、実装コントラクトを初期化した人がそれを操れることに変わりはない。

参考: [Unprotected upgradeable contract](https://github.com/crytic/slither/wiki/Detector-Documentation#unprotected-upgradeable-contract)
