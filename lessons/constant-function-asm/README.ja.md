# constant-function-asm: view の中のアセンブリ

[English](README.md) | 日本語

`latestPrice` は `view` と宣言されているが、アセンブリの中で `sstore` を使って `reads` に書き込む。
コンパイラはアセンブリの中身を確かめられないので、solc 0.4 は何も言わずにこれを受け入れる。0.5.0 以降、`view` の呼び出しには `STATICCALL` が使われ、この書き込みで revert する。
`fixed.sol` は `view` を外す。

この課題には solc 0.4.26 が必要（`solc-select install 0.4.26`）。
リポジトリのルートで、`export SOLC_VERSION=0.4.26` を一度実行してから試す。

```sh
slither lessons/constant-function-asm/vulnerable.sol --detect constant-function-asm
slither lessons/constant-function-asm/fixed.sol --detect constant-function-asm
```

solc 0.4 のコードでは、Slither はアセンブリを含む `view` 関数をすべて報告する。読むだけのものでも同じだ。Slither にも見分けられないからだ。

参考: [Constant functions using assembly code](https://github.com/crytic/slither/wiki/Detector-Documentation#constant-functions-using-assembly-code)
