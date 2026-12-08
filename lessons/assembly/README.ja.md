# assembly: 要らないアセンブリ

[English](README.md) | 日本語

`list` はインラインアセンブリで `extcodesize` を読む。
コンパイラはアセンブリの中身を確かめないので、アセンブリはどれも、読む人や監査する人が手で確かめなければならないコードになる。solc 0.8.0 以降は、`target.code.length` で同じ値を普通の Solidity として書ける。
`fixed.sol` は `target.code.length` を使う。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/assembly/vulnerable.sol --detect assembly
slither lessons/assembly/fixed.sol --detect assembly
```

コンストラクタの実行中はコードの大きさが 0 なので、このチェックでコントラクトでないことまでは証明できない。

参考: [Assembly usage](https://github.com/crytic/slither/wiki/Detector-Documentation#assembly-usage)
