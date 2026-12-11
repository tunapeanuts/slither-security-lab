# 腕試し High 2: Raffle

[English](README.md) | 日本語

`Raffle.sol` はくじのコントラクト。
参加者は自分や友人のために券を買う。
オーナーが当選者を選ぶと当選者が賞金をすべて受け取り、その後オーナーがくじを閉じる。

公開の前に Slither で監査する。どの detector を使うかは示さない。

1. **見つける**：`slither Raffle.sol` ですべての detector を実行し、Slither が影響度 High とする警告を選び出す。その detector の名前を `answer 名前…` で答える。
2. **直す**：Lab が作業用のコピーを用意する。`edit` で開くか、好きなエディタで `.slither-lab-work/high-2/Raffle.sol` を開いて直す。`slither Raffle.sol` で High の警告が 0 件になり、`buyTickets`、`draw`、`close` が残っていればクリア。

Medium 以下の警告は残ってもよい。直す手順をクリアすると `solution` で解説付きの模範解答が開く。Tab で自分のコードと切り替えられる。

## ヒント

- 警告はそれぞれ `Detector: 名前` の行で始まる。影響度は `help 名前` で確かめられる。
- `holders` に多くのアドレスを並べたとき、1 回の支払いで何枚買えるかを考える。
- weak-prng はコントラクトの中だけでは直せない。講座ではオラクルから乱数を受け取った。`draw` が乱数を引数で受け取ってもよい。
- ここに出る High の detector は、どれも入門か High の章で扱った。その課題によくある直し方が書いてある。
