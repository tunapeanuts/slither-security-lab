# reused-constructor: 二度渡した引数

[English](README.md) | 日本語

`Store` は `Fees` のコンストラクタに 100 を渡し、`DiscountStore` も同じコンストラクタに 50 を渡す。
solc 0.4 は警告を出すだけだ。親のコンストラクタは一度しか実行されないので、使われるのは二つの値のどちらか一方だけになる。`DiscountStore` のコンパイル結果では 50 が使われ、`Store` が求めた 100 は黙って捨てられる。`Store` 向けに書いたコードは、自分の手数料を当てにできなくなる。
`fixed.sol` では `Store` がコンストラクタの引数で手数料を受け取るので、値を渡す場所は一つだけになる。

この課題には solc 0.4.26 が必要（`solc-select install 0.4.26`）。
リポジトリのルートで、`export SOLC_VERSION=0.4.26` を一度実行してから試す。

```sh
slither lessons/reused-constructor/vulnerable.sol --detect reused-constructor
slither lessons/reused-constructor/fixed.sol --detect reused-constructor
```

solc 0.5.0 以降は親コンストラクタの引数を二度渡すとエラーになるので、この課題は solc 0.4.26 を使う。

参考: [Reused base constructors](https://github.com/crytic/slither/wiki/Detector-Documentation#reused-base-constructors)
