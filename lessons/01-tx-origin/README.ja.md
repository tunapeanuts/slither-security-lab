# 01 最初の検出結果を読む

[English](README.md) | 日本語

この課題では、Slither が `tx.origin` による認可をどう報告するかを確かめる。
対象の `vulnerable.sol` と `fixed.sol` は、認可条件の一語だけが異なる。

## 先にコードを読む

`vulnerable.sol` の12行目は `tx.origin == owner` を確認し、13行目は Ether を `msg.sender` に送る。
所有者が別のコントラクトを呼び、そのコントラクトが `OriginWallet.withdraw()` を呼ぶと、値は次のようになる。

```text
所有者 → 呼び出し元コントラクト → OriginWallet.withdraw()
tx.origin  = 所有者
msg.sender = 呼び出し元コントラクト
```

この場合、12行目の条件を通過し、13行目の送金先は呼び出し元コントラクトになる。
`fixed.sol` は12行目を `msg.sender == owner` に変え、この呼び出し経路を拒否する。

## 1. detector を探す

リポジトリのルートで実行する。

```sh
export SOLC_VERSION=0.8.20
slither --list-detectors | grep tx-origin
```

シェルから直接試す場合は、この `export` を最初に一度実行する。`./lab` では課題に合わせて自動設定される。

一覧の `tx-origin` は detector の名前で、`Medium` は影響度と確信度を表す。

## 2. 脆弱な例を解析する

```sh
slither lessons/01-tx-origin/vulnerable.sol --detect tx-origin
```

`--detect tx-origin` は、実行する detector を一つに絞る。
`'solc ...' running` は Slither がコンパイラを呼んでいるログで、コントラクトをデプロイしたり送金したりしているわけではない。

出力の `vulnerable.sol#11-15` は警告対象の関数、`vulnerable.sol#12` は問題になった認可条件を示す。
`uses tx.origin for authorization` は Slither が報告した理由である。
最後の `1 contracts with 1 detectors), 1 result(s) found` は、1コントラクトを1 detector で調べ、警告が1件出たという意味になる。

## 3. 修正版を解析する

```sh
diff -u lessons/01-tx-origin/vulnerable.sol lessons/01-tx-origin/fixed.sol
slither lessons/01-tx-origin/fixed.sol --detect tx-origin
```

`diff` は異なる行を表示するため、差分がある場合は終了コード `1` を返す。
修正版の `0 result(s) found` は、指定した `tx-origin` detector が警告を出さなかったという意味である。
他の detector による警告や、実際に攻撃できるかどうかは、この結果だけでは分からない。

参考: [Detector Documentation の tx.origin](https://github.com/crytic/slither/wiki/Detector-Documentation#dangerous-usage-of-txorigin)
Solidity の説明: [Security Considerations の tx.origin](https://docs.soliditylang.org/en/latest/security-considerations.html#tx-origin)
