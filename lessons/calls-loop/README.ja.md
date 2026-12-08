# calls-loop: 一人の失敗で全員が止まる

[English](README.md) | 日本語

`payAll` は一つのループで全員にトークンを送る。
トークンがそのアドレスへの送金を止めているなどで一件でも失敗すると、呼び出し全体が revert し、誰も支払いを受けられない。`join` のたびにリストも伸び、十分に長くなると一つのブロックに収まらなくなる。
`fixed.sol` は、それぞれが受け取る額を記録するだけにする。受け取る人はそれぞれ自分で `claim` を呼ぶ。

リポジトリのルートで、`export SOLC_VERSION=0.8.20` を一度実行してから試す。

```sh
slither lessons/calls-loop/vulnerable.sol --detect calls-loop
slither lessons/calls-loop/fixed.sol --detect calls-loop
```

利用者がそれぞれ自分の分を引き出す形を、pull パターンと呼ぶ。こうすれば、一人の失敗はその人にしか影響しない。

参考: [Calls inside a loop](https://github.com/crytic/slither/wiki/Detector-Documentation/#calls-inside-a-loop)
