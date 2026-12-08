# pyth-unchecked-confidence: Ignoring how sure the price is

English | [日本語](README.ja.md)

A Pyth price comes with `conf`, a confidence interval that says how far the real price may be from `price`.
When markets are thin or moving fast, `conf` can grow large. `maxBorrow` ignores it and lends against a price that may be far off.
`fixed.sol` rejects the price when `conf` is more than 2% of it.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/pyth-unchecked-confidence/vulnerable.sol --detect pyth-unchecked-confidence
slither lessons/pyth-unchecked-confidence/fixed.sol --detect pyth-unchecked-confidence
```

How wide an interval to accept depends on the application. 2% is only an example.

See also: [Pyth unchecked confidence level](https://github.com/crytic/slither/wiki/Detector-Documentation#pyth-unchecked-confidence-level)
