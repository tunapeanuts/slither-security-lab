# reentrancy-unlimited-gas: 2300 ガスのおかげで安全なだけ

[English](README.md) | 日本語

`withdraw` は `transfer` で Ether を送ってから残高を 0 にする。入門の reentrancy-eth と同じ順番だ。
`transfer` が渡すのは 2300 ガスだけで、受取人が `withdraw` をもう一度呼ぶには足りないので、今はこれで安全だ。しかしその安全はガスの値段に頼っている。アップグレードでストレージへの書き込みが安くなったり、コードを `call` に書き換えたりすれば、reentrancy-eth になる。
`fixed.sol` は送金の前に残高を 0 にする。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/reentrancy-unlimited-gas/vulnerable.sol --detect reentrancy-unlimited-gas
slither lessons/reentrancy-unlimited-gas/fixed.sol --detect reentrancy-unlimited-gas
```

これは実際に起きかけた。2019 年、予定されていたガスの変更でこの形のコードが攻撃できるようになるとわかり、Constantinople アップグレードが延期された。

参考: [Reentrancy vulnerabilities](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities-5)
