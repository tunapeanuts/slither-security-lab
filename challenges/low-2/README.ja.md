# 腕試し Low 2: Airdrop

[English](README.md) | 日本語

`Airdrop.sol` はトークンを配るコントラクト。
利用者が登録すると、オーナーが登録者全員に同じ量を送る。

公開の前に Slither で監査する。どの detector を使うかは示さない。

1. **見つける**：`slither Airdrop.sol` ですべての detector を実行し、Slither が影響度 Low とする警告を選び出す。その detector の名前を `answer 名前…` で答える。
2. **直す**：Lab が作業用のコピーを用意する。`edit` で開くか、好きなエディタで `.slither-lab-work/low-2/Airdrop.sol` を開いて直す。`slither Airdrop.sol` で Low の警告が 0 件になり、`register`、`airdrop` が残っていればクリア。

Informational と Optimization の警告は残ってもよい。直す手順をクリアすると `solution` で解説付きの模範解答が開く。Tab で自分のコードと切り替えられる。

## ヒント

- 警告はそれぞれ `Detector: 名前` の行で始まる。影響度は `help 名前` で確かめられる。
- `_` を実行しない修飾子は、黙って戻らずに revert するべき。
- calls-loop は、講座では各自に受け取りに来てもらう形に変えた。そのための関数を足してもよい。
- ここに出る Low の detector は、どれも Low の章で扱った。その課題によくある直し方が書いてある。
