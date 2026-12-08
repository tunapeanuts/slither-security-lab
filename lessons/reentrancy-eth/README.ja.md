# reentrancy-eth: 警告の根拠をコードで追う

[English](README.md) | 日本語

`withdraw` は Ether を送った後で残高をゼロにする。
送金先がコントラクトなら、残高を消す前に `withdraw` を再度呼べる可能性がある。

## 操作

リポジトリのルートで実行する。

```sh
export SOLC_VERSION=0.8.20
slither lessons/reentrancy-eth/vulnerable.sol --detect reentrancy-eth
```

シェルから直接試す場合は、この `export` を最初に一度実行する。`./lab` では課題に合わせて自動設定される。

警告に表示される外部呼び出しと、呼び出し後に書き込まれる状態変数をコード上で確認する。
`fixed.sol` では残高を先に更新する。
後続の送金が失敗すると `require` により処理全体が revert する。

```sh
slither lessons/reentrancy-eth/fixed.sol --detect reentrancy-eth
```

静的解析の警告だけで攻撃の成立は確定しない。
必要に応じてテストや手作業で呼び出し経路を確かめる。

参考: [Detector Documentation](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities-1)
