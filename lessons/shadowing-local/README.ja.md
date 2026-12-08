# shadowing-local: owner = owner

[English](README.md) | 日本語

`transferOwnership` の引数は `owner` という名前で、状態変数と同じだ。関数の中では、`owner` は引数を指す。
`owner = owner` は引数を自分自身に代入するだけで、本当の owner は変わらない。呼び出しは成功するので、元の owner は新しいマルチシグなどに権限を移したと思い込むが、実際には移っていない。
`fixed.sol` は引数を `newOwner` と名づける。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/shadowing-local/vulnerable.sol --detect shadowing-local
slither lessons/shadowing-local/fixed.sol --detect shadowing-local
```

solc はこの隠蔽を警告するが、コードはコンパイルできてしまう。`_owner` や `newOwner` のような名前にすれば区別できる。

参考: [Local variable shadowing](https://github.com/crytic/slither/wiki/Detector-Documentation#local-variable-shadowing)
