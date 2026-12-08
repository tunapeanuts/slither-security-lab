# too-many-digits: Counting zeros

English | [日本語](README.ja.md)

`DRIP` is written as `10000000000000000000`. Is that 1 ether or 10? It has 19 zeros, so it is 10 ether, ten times what the author meant.
Long numbers are easy to get wrong, and the mistake is hard to see.
`fixed.sol` writes `1 ether`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/too-many-digits/vulnerable.sol --detect too-many-digits
slither lessons/too-many-digits/fixed.sol --detect too-many-digits
```

Solidity also accepts `1e18` and underscores such as `1_000_000`.

See also: [Too many digits](https://github.com/crytic/slither/wiki/Detector-Documentation#too-many-digits)
