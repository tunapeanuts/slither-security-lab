# 腕試し Medium 1: Payroll

[English](README.md) | 日本語

`Payroll.sol` は給料を払うコントラクト。
オーナーが資金を入れ、従業員ごとに月給と働いた日数を記録する。
従業員はその日数分の給料を引き出す。

公開の前に Slither で監査する。どの detector を使うかは示さない。

1. **見つける**：`slither Payroll.sol` ですべての detector を実行し、Slither が影響度 Medium とする警告を選び出す。その detector の名前を `answer 名前…` で答える。
2. **直す**：Lab が作業用のコピーを用意する。`edit` で開くか、好きなエディタで `.slither-lab-work/medium-1/Payroll.sol` を開いて直す。`slither Payroll.sol` で Medium の警告が 0 件になり、`setSalary`、`logDays`、`withdraw` が残っていればクリア。

Low 以下の警告は残ってもよい。直す手順をクリアすると `solution` で解説付きの模範解答が開く。Tab で自分のコードと切り替えられる。

## ヒント

- 警告はそれぞれ `Detector: 名前` の行で始まる。影響度は `help 名前` で確かめられる。
- 整数の割り算は余りを捨てる。計算の順番に気を付ける。
- 1 か所の修正で複数の警告が消えることもある。
- ここに出る Medium の detector は、どれも入門か Medium の章で扱った。その課題によくある直し方が書いてある。
