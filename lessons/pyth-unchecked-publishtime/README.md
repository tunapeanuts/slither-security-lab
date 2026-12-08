# pyth-unchecked-publishtime: A price from long ago

English | [日本語](README.ja.md)

`getPriceUnsafe` returns the last price Pyth has stored, however old it is.
`maxBorrow` never looks at `publishTime`, so a price from hours or days ago can decide how much someone may borrow.
`fixed.sol` rejects prices more than 60 seconds old.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/pyth-unchecked-publishtime/vulnerable.sol --detect pyth-unchecked-publishtime
slither lessons/pyth-unchecked-publishtime/fixed.sol --detect pyth-unchecked-publishtime
```

`getPriceNoOlderThan`, from the pyth-deprecated-functions lesson, does the same check for you.

See also: [Pyth unchecked publishTime](https://github.com/crytic/slither/wiki/Detector-Documentation#pyth-unchecked-publishtime)
