# pyth-deprecated-functions: A deprecated Pyth function

English | [日本語](README.ja.md)

`maxBorrow` reads the price with `getPrice`, which Pyth has deprecated.
`getPrice` accepts any price younger than a time limit set by the contract, which the caller does not choose.
`fixed.sol` uses `getPriceNoOlderThan`, which states the maximum age, 60 seconds, in the call itself.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/pyth-deprecated-functions/vulnerable.sol --detect pyth-deprecated-functions
slither lessons/pyth-deprecated-functions/fixed.sol --detect pyth-deprecated-functions
```

`IPyth` is written out in the file. The detector recognizes it by the interface name and the deprecated function names.

See also: [Pyth deprecated functions](https://github.com/crytic/slither/wiki/Detector-Documentation#pyth-deprecated-functions)
