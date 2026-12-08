# shadowing-builtin: 止めない require

[English](README.md) | 日本語

`Bank` は `require` という名前の関数を自分で定義していて、それは revert せずにイベントを出す。`Bank` の中では、これが Solidity 組み込みの `require` に取って代わる。
`sweep` の owner チェックは失敗を記録するだけで先へ進むので、誰でも銀行を空にできる。
`fixed.sol` は自前の `require` を消す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/shadowing-builtin/vulnerable.sol --detect shadowing-builtin
slither lessons/shadowing-builtin/fixed.sol --detect shadowing-builtin
```

`assert`、`keccak256`、`this` など、組み込みの名前ならどれでも同じことが起きる。solc は警告するだけだ。

参考: [Built-in Symbol Shadowing](https://github.com/crytic/slither/wiki/Detector-Documentation#builtin-symbol-shadowing)
