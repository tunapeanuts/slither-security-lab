# shadowing-abstract: 二人の admin

[English](README.md) | 日本語

`VaultStorage` は変数を宣言するだけのコントラクトだ。`Vault` は `admin` をもう一度宣言し、`VaultStorage` の `admin` を隠している。
コンストラクタが設定するのは `Vault.admin` だが、`Pausable.pause` が確かめるのは `VaultStorage.admin` で、こちらは `address(0)` のままだ。緊急時でも誰も金庫を止められない。
`fixed.sol` は二つ目の宣言を消し、継承した `admin` を設定する。

この課題には solc 0.5.17 が必要（`solc-select install 0.5.17`）。
リポジトリのルートで、`export SOLC_VERSION=0.5.17` を一度実行してから試す。

```sh
slither lessons/shadowing-abstract/vulnerable.sol --detect shadowing-abstract
slither lessons/shadowing-abstract/fixed.sol --detect shadowing-abstract
```

High の章の shadowing-state を、実装された関数を持たない親コントラクトに当てはめたものだ。その課題と同じく、0.6.0 以降はこのコードを拒むので solc 0.5.17 を使う。

参考: [State variable shadowing from abstract contracts](https://github.com/crytic/slither/wiki/Detector-Documentation#state-variable-shadowing-from-abstract-contracts)
