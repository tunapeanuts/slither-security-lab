# erc20-interface: 何も返さない transfer

[English](README.md) | 日本語

ERC-20 では `transfer` は `bool` を返すと決まっている。`vulnerable.sol` の `Coin.transfer` は何も返さない。
標準の `IERC20` インターフェースを通して `Coin` を呼ぶコントラクトは、32 バイトの戻り値を待つ。solc 0.4.22 以降、何も返ってこない呼び出しは revert するので、そのコントラクトでは `Coin` をまったく使えない。
`fixed.sol` は `true` を返す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/erc20-interface/vulnerable.sol --detect erc20-interface
slither lessons/erc20-interface/fixed.sol --detect erc20-interface
```

Ethereum の USDT など、広く使われているトークンにもこの問題がある。OpenZeppelin の SafeERC20 のようなライブラリは、こうしたトークンを扱うためにある。

参考: [Incorrect erc20 interface](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-erc20-interface)
