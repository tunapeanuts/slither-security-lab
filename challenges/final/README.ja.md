# 腕試し 最終問題: Vault

[English](README.md) | 日本語

`Vault.sol` はトークンを預かる金庫。
利用者がトークンを預け、keeper がそれを運用する。運用先に貸し出したり、保守用のモジュールを実行したりする。
最後の問題なので、3 つの影響度の警告が混ざっている。

公開の前に Slither で監査する。どの detector を使うかは示さない。

1. **見つける**：`slither Vault.sol` ですべての detector を実行し、Slither が影響度 High、Medium、Low とする警告をすべて選び出す。その detector の名前を `answer 名前…` で答える。
2. **直す**：Lab が作業用のコピーを用意する。`edit` で開くか、好きなエディタで `.slither-lab-work/final/Vault.sol` を開いて直す。`slither Vault.sol` で High、Medium、Low の警告が 0 件になり、`depositFor`、`withdraw`、`lend`、`runModule`、`setKeeper` が残っていればクリア。

Informational と Optimization の警告は残ってもよい。直す手順をクリアすると `solution` で解説付きの模範解答が開く。Tab で自分のコードと切り替えられる。

## ヒント

- 警告はそれぞれ `Detector: 名前` の行で始まる。影響度は `help 名前` で確かめられる。
- controlled-delegatecall は、外から決めたアドレスへ `delegatecall` する限り消えない。コンストラクタで設定した `immutable` でも同じ。講座では信頼できる相手に普通の call を使った。
- `depositFor` は他の人の残高に入金してもよい。問題は誰のトークンを引き出すか。
- ここに出る detector は、どれもこれまでの章で扱った。その課題によくある直し方が書いてある。
