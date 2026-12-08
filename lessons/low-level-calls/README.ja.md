# low-level-calls: トークンを手で呼ぶ

[English](README.md) | 日本語

`pay` は手で書いたシグネチャの文字列を使い、`call` でトークンを呼ぶ。
低水準の呼び出しは、Solidity がふだん行う確認を飛ばす。コードのないアドレスへの呼び出しは成功するので、`token` がまちがっていると、何も送られていないのに `pay` は成功を返す。シグネチャ文字列の打ち間違いも、コンパイラは見つけない。
`fixed.sol` は `IERC20` インターフェースを通してトークンを呼ぶ。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/low-level-calls/vulnerable.sol --detect low-level-calls
slither lessons/low-level-calls/fixed.sol --detect low-level-calls
```

Ether を送るときなど、`call` が必要なコードもある。Slither はすべての低水準呼び出しを報告し、一つひとつ見直せるようにしている。

参考: [Low-level calls](https://github.com/crytic/slither/wiki/Detector-Documentation#low-level-calls)
