# chronicle-unchecked-price: Trusting the oracle blindly

English | [日本語](README.ja.md)

`maxBorrow` uses the price from the Chronicle oracle without checking it.
An oracle can stop updating, for example when it is shut down. A loan limit computed from an old or invalid price lets borrowers take out more than their collateral is worth.
`fixed.sol` uses `tryReadWithAge`, checks that a value was returned, and rejects prices more than an hour old.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/chronicle-unchecked-price/vulnerable.sol --detect chronicle-unchecked-price
slither lessons/chronicle-unchecked-price/fixed.sol --detect chronicle-unchecked-price
```

`IChronicle` is written out in the file. The detector recognizes it by the interface name and the function names `read` and `tryReadWithAge`.

See also: [Chronicle unchecked price](https://github.com/crytic/slither/wiki/Detector-Documentation#chronicle-unchecked-price)
