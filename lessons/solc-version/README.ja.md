# solc-version: 既知のバグを持つコンパイラ

[English](README.md) | 日本語

`vulnerable.sol` は solc 0.8.20 に固定している。Slither が持つコンパイラの既知バグの一覧には、この版のバグが三つ載っている。
このコントラクトはそのどれにも当たらないが、コードを書き足すたびに一覧と照らし合わせる必要がある。既知のバグがない版なら、その手間がなくなる。
`fixed.sol` は同じコードを、Slither の一覧で既知のバグがない solc 0.8.24 にしたものだ。

この課題には solc 0.8.20 と 0.8.24 が必要（`solc-select install 0.8.20 0.8.24`）。
リポジトリのルートで、ファイルごとにコンパイラを指定して試す。

```sh
SOLC_VERSION=0.8.20 slither lessons/solc-version/vulnerable.sol --detect solc-version
SOLC_VERSION=0.8.24 slither lessons/solc-version/fixed.sol --detect solc-version
```

この教材のほかの 0.8.20 の課題でも、同じ結果が出る。Slither の既知バグの一覧は Slither 0.11.6 に入っているもので、新しく見つかったバグは載っていないことがある。

参考: [Incorrect versions of Solidity](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-versions-of-solidity)
