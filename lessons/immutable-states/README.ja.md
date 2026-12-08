# immutable-states: 一度だけ設定する owner

[English](README.md) | 日本語

`owner` はコンストラクタで設定され、そのあとは変わらない。それでも普通の状態変数なので、読むたびにストレージを見に行く。
`immutable` の変数もコンストラクタで設定するが、その値はデプロイされるコードに書き込まれるので、定数と同じくらい安く読める。
`fixed.sol` は `owner` を `immutable` と宣言する。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/immutable-states/vulnerable.sol --detect immutable-states
slither lessons/immutable-states/fixed.sol --detect immutable-states
```

コードを書く時点で値が決まっていれば `constant`、`msg.sender` のようにデプロイのときに決まるなら `immutable` を使う。

参考: [State variables that could be declared immutable](https://github.com/crytic/slither/wiki/Detector-Documentation#state-variables-that-could-be-declared-immutable)
