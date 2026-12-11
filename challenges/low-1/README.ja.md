# 腕試し Low 1: Treasury

[English](README.md) | 日本語

`Treasury.sol` はプロトコルの手数料を預かるコントラクト。
管理者は手数料率と資金の受取人を決め、管理者の役目を他の人に渡すこともできる。

公開の前に Slither で監査する。どの detector を使うかは示さない。

1. **見つける**：`slither Treasury.sol` ですべての detector を実行し、Slither が影響度 Low とする警告を選び出す。その detector の名前を `answer 名前…` で答える。
2. **直す**：Lab が作業用のコピーを用意する。`edit` で開くか、好きなエディタで `.slither-lab-work/low-1/Treasury.sol` を開いて直す。`slither Treasury.sol` で Low の警告が 0 件になり、`setAdmin`、`setCollector`、`setFee`、`sweep` が残っていればクリア。

Informational と Optimization の警告は残ってもよい。直す手順をクリアすると `solution` で解説付きの模範解答が開く。Tab で自分のコードと切り替えられる。

## ヒント

- 警告はそれぞれ `Detector: 名前` の行で始まる。影響度は `help 名前` で確かめられる。
- missing-zero-check はコンストラクタも見ている。
- ここに出る Low の detector は、どれも Low の章で扱った。その課題によくある直し方が書いてある。
