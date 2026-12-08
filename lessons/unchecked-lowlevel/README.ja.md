# unchecked-lowlevel: 検出対象を絞って修正を確かめる

[English](README.md) | 日本語

低水準の `call` は、呼び出し先が失敗しても結果を `bool` で返す。
戻り値を無視すると、送金に失敗しても `forward` が成功したように見える。

## 操作

リポジトリのルートで実行する。

```sh
export SOLC_VERSION=0.8.20
slither lessons/unchecked-lowlevel/vulnerable.sol --detect unchecked-lowlevel
slither lessons/unchecked-lowlevel/vulnerable.sol --detect unchecked-lowlevel --json -
```

シェルから直接試す場合は、この `export` を最初に一度実行する。`./lab` では課題に合わせて自動設定される。

JSON の `results.detectors` から `check`、`impact`、`confidence`、`elements` を探す。
`fixed.sol` では戻り値を確認して失敗時に revert する。

```sh
slither lessons/unchecked-lowlevel/fixed.sol --detect unchecked-lowlevel
```

参考: [Detector Documentation](https://github.com/crytic/slither/wiki/Detector-Documentation#unchecked-low-level-calls)
