# 腕試し High 1: Crowdfund

[English](README.md) | 日本語

`Crowdfund.sol` はクラウドファンディングのコントラクト。
支援者は締め切りまで Ether を出す。目標に届けば作成者が受け取り、届かなければ支援者が取り戻す。
作成者は支援者にお礼のトークンも払う。

公開の前に Slither で監査する。どの detector を使うかは示さない。

1. **見つける**：`slither Crowdfund.sol` ですべての detector を実行し、Slither が影響度 High とする警告を選び出す。その detector の名前を `answer 名前…` で答える。
2. **直す**：Lab が作業用のコピーを用意する。`edit` で開くか、好きなエディタで `.slither-lab-work/high-1/Crowdfund.sol` を開いて直す。`slither Crowdfund.sol` で High の警告が 0 件になり、`pledge`、`claim`、`refund`、`sendReward` が残っていればクリア。

Medium 以下の警告は残ってもよい。直す手順をクリアすると、`solution` で解説付きの模範解答が開く。Tab で自分のコードと切り替えられる。

## ヒント

- 警告はそれぞれ `Detector: 名前` の行で始まる。影響度は `help 名前` で確かめられる。
- 1 か所の修正で、複数の警告が消えることもある。
- ここに出る High の detector は、どれも入門か High の章で扱った。その課題に、よくある直し方が書いてある。
