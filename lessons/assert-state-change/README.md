# assert-state-change: An assert that counts

English | [日本語](README.ja.md)

`buy` writes `assert(++sold <= MAX)`. The `assert` both increases `sold` and checks the limit.
`assert` is meant for conditions that can never be false if the code is correct. Mixing a state change into it is easy to overlook, and deleting the line, for example to save gas, would silently stop counting sales. A failed `assert` also gives the buyer only a generic panic instead of a message.
`fixed.sol` checks with `require` and increases `sold` on its own line.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/assert-state-change/vulnerable.sol --detect assert-state-change
slither lessons/assert-state-change/fixed.sol --detect assert-state-change
```

Use `require` for checks on input and state that can legitimately fail, and keep `assert` for invariants.

See also: [Assert state change](https://github.com/crytic/slither/wiki/Detector-Documentation#assert-state-change)
