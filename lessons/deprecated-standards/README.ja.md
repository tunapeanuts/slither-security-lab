# deprecated-standards: throw と suicide

[English](README.md) | 日本語

`Wallet` は古い Solidity で書かれている。止めるのに `throw`、コントラクトを消すのに `suicide` を使う。
どちらも非推奨になり、solc 0.5.0 で取り除かれた。`require` と違い、`throw` は止めた理由を伝えられない。
`fixed.sol` は `require` と `selfdestruct` を使う。

この課題には solc 0.4.26 が必要（`solc-select install 0.4.26`）。
リポジトリのルートで、`export SOLC_VERSION=0.4.26` を一度実行してから試す。

```sh
slither lessons/deprecated-standards/vulnerable.sol --detect deprecated-standards
slither lessons/deprecated-standards/fixed.sol --detect deprecated-standards
```

この課題は、このコードを受け付ける最後のコンパイラである solc 0.4.26 を使う。`selfdestruct` 自体も solc 0.8.18 から非推奨で、Cancun アップグレード以降はほとんどの場合コントラクトを消さなくなった。

参考: [Deprecated standards](https://github.com/crytic/slither/wiki/Detector-Documentation#deprecated-standards)
