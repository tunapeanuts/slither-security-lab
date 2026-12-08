# reentrancy-balance: 一度払って二度買う

[English](README.md) | 日本語

`buy()` はトークン残高を記録し、買い手にコールバックで支払わせてから、残高が `PRICE` 分増えたか確かめる。
買い手の `pay()` は、支払う前に `buy()` をもう一度呼べる。入れ子の呼び出しはそれぞれ自分の `before` を記録するが、最後に一度支払えばすべての確認が通るので、一回分の支払いで何個も買える。
`fixed.sol` はコールバックに頼らず、`transferFrom` で代金を引き出す。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/reentrancy-balance/vulnerable.sol --detect reentrancy-balance
slither lessons/reentrancy-balance/fixed.sol --detect reentrancy-balance
```

外部呼び出しの前に読んだ残高は、呼び出しの後には古くなっていることがある。資金の移動を自分で行うか、再入を防いだうえで測る。

参考: [Reentrancy vulnerabilities leading to outdated balance checks](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities)
