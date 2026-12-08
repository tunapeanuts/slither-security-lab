# calls-loop: One failure stops everyone

English | [日本語](README.ja.md)

`payAll` sends tokens to every recipient in one loop.
If one transfer fails, for example because the token has blocked that address, the whole call reverts and nobody gets paid. The list also grows with each `join`, and a long enough list no longer fits in a block.
`fixed.sol` only records what each recipient is owed. Each recipient then calls `claim` on their own.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/calls-loop/vulnerable.sol --detect calls-loop
slither lessons/calls-loop/fixed.sol --detect calls-loop
```

Letting each user withdraw their own share is called the pull pattern. One user's failure then affects only that user.

See also: [Calls inside a loop](https://github.com/crytic/slither/wiki/Detector-Documentation/#calls-inside-a-loop)
