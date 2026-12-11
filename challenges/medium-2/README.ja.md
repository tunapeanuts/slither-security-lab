# 腕試し Medium 2: Market

[English](README.md) | 日本語

`Market.sol` は招待制のマーケット。
出品者はトークンの価格で品物を出し、買える人を選ぶ。
マーケットは 1% の手数料を取り、オーナーはそれを引き出してからマーケットを閉じる。

公開の前に Slither で監査する。どの detector を使うかは示さない。

1. **見つける**：`slither Market.sol` ですべての detector を実行し、Slither が影響度 Medium とする警告を選び出す。その detector の名前を `answer 名前…` で答える。
2. **直す**：Lab が作業用のコピーを用意する。`edit` で開くか、好きなエディタで `.slither-lab-work/medium-2/Market.sol` を開いて直す。`slither Market.sol` で Medium の警告が 0 件になり、`list`、`allow`、`cancel`、`buy`、`withdrawFees`、`close` が残っていればクリア。

Low 以下の警告は残ってもよい。直す手順をクリアすると `solution` で解説付きの模範解答が開く。Tab で自分のコードと切り替えられる。

## ヒント

- 警告はそれぞれ `Detector: 名前` の行で始まる。影響度は `help 名前` で確かめられる。
- 構造体を `delete` しても、中の mapping はそのまま残る。出品、取り消し、再出品と進んだ品物で何が起きるかを考える。
- コントラクトには誰でもトークンを送れる。
- ここに出る Medium の detector は、どれも入門か Medium の章で扱った。その課題によくある直し方が書いてある。
