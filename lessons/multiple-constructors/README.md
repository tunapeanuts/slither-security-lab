# multiple-constructors: Two constructors

English | [日本語](README.ja.md)

solc 0.4.22 introduced the `constructor` keyword but still treated a function named after the contract as a constructor.
`Token` has both. Only the first, `constructor()`, runs, so `totalSupply`, which only `Token()` sets, stays 0.
`fixed.sol` keeps one `constructor` that sets both values.

This lesson needs solc 0.4.22 (`solc-select install 0.4.22`).
From the repository root, run `export SOLC_VERSION=0.4.22` once, then try:

```sh
slither lessons/multiple-constructors/vulnerable.sol --detect multiple-constructors
slither lessons/multiple-constructors/fixed.sol --detect multiple-constructors
```

Later compilers reject a contract with both, so this lesson needs exactly solc 0.4.22.

See also: [Multiple constructor schemes](https://github.com/crytic/slither/wiki/Detector-Documentation#multiple-constructor-schemes)
