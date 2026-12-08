# pragma: 二つのファイル、二つの版

[English](README.md) | 日本語

`vulnerable.sol` は `^0.8.0`、つまり 0.8 のどのコンパイラでもよいと書いているが、ちょうど 0.8.20 を求める `Ownable.sol` を import している。
二つのファイルの約束が食い違っている。`vulnerable.sol` を読んだ人は 0.8 のどのコンパイラでも通ると思うが、実際に使えるのは 0.8.20 だけで、pragma を見るチェックもファイルごとに違う答えを出す。
`fixed.sol` は `Ownable.sol` と同じ `0.8.20` を使う。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/pragma/vulnerable.sol --detect pragma
slither lessons/pragma/fixed.sol --detect pragma
```

この課題は `vulnerable.sol`、`fixed.sol`、共通の `Ownable.sol` の三つのファイルからなる。`cat Ownable.sol` で中身を見られる。

参考: [Different pragma directives are used](https://github.com/crytic/slither/wiki/Detector-Documentation#different-pragma-directives-are-used)
