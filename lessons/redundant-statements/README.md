# redundant-statements: deadline;

English | [日本語](README.ja.md)

`swap` takes a `deadline`, but the only line that uses it is `deadline;`, which does nothing. It is a common way to silence the compiler's unused-parameter warning.
Callers believe their swap fails after the deadline. It does not, so a transaction that waited in the mempool can still run much later, at a worse price.
`fixed.sol` checks `block.timestamp <= deadline`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/redundant-statements/vulnerable.sol --detect redundant-statements
slither lessons/redundant-statements/fixed.sol --detect redundant-statements
```

A statement with no effect is usually a leftover. Here it hides a check that was never written.

See also: [Redundant Statements](https://github.com/crytic/slither/wiki/Detector-Documentation#redundant-statements)
