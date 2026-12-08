# rtlo: 逆向きに見えるコード

[English](README.md) | 日本語

`vulnerable.sol` の 14 行目には、コメントの中に U+202E（右から左への上書き）という文字が隠れている。
この文字に従うエディタやレビュー画面では引数が `p ,h` の順に見え、プレイヤー `p` が賞金を受け取るように読める。コンパイラが読む順は `h, p` なので、9 割を受け取るのは胴元になる。
`fixed.sol` には隠れた文字がなく、プレイヤーを先に渡す。

この課題には solc 0.5.17 が必要（`solc-select install 0.5.17`）。
リポジトリのルートで、`export SOLC_VERSION=0.5.17` を一度実行してから試す。

```sh
slither lessons/rtlo/vulnerable.sol --detect rtlo
slither lessons/rtlo/fixed.sol --detect rtlo
```

`./lab` の中では、`cat` や `less` がこの文字を `<U+202E>` と表示する。
solc 0.7.6 以降は、上書きを閉じないままのコメントをエラーにする。そのためこの課題は solc 0.5.17 を使う。閉じた上書きでも、コメントや文字列の見た目はごまかせる。

参考: [Right-To-Left-Override control character is used](https://github.com/crytic/slither/wiki/Detector-Documentation#right-to-left-override-character)
