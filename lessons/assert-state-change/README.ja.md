# assert-state-change: 数を数える assert

[English](README.md) | 日本語

`buy` は `assert(++sold <= MAX)` と書く。この `assert` は `sold` を増やすことと、上限を確かめることを同時にしている。
`assert` は、コードが正しければ決して偽にならない条件のためのものだ。そこに状態の変更を混ぜると見落としやすく、ガスを減らすためなどにこの行を消すと、販売数を数えなくなっても気づかない。`assert` が失敗したとき、買い手には理由のない panic しか返らない。
`fixed.sol` は `require` で確かめ、`sold` は別の行で増やす。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/assert-state-change/vulnerable.sol --detect assert-state-change
slither lessons/assert-state-change/fixed.sol --detect assert-state-change
```

入力や状態のように正当に失敗しうるものは `require` で確かめ、`assert` は不変条件のためにとっておく。

参考: [Assert state change](https://github.com/crytic/slither/wiki/Detector-Documentation#assert-state-change)
