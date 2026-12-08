# naming-convention: Mint or mint?

English | [日本語](README.ja.md)

Solidity's style guide names functions in mixedCase, like `mint`, and constants in UPPER_CASE, like `MAX_SUPPLY`. `vulnerable.sol` has `Mint` and `maxSupply`.
Names that break the convention make code harder to read. `Mint` looks like a contract or an event, and `maxSupply` like a variable that might change.
`fixed.sol` uses `mint` and `MAX_SUPPLY`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/naming-convention/vulnerable.sol --detect naming-convention
slither lessons/naming-convention/fixed.sol --detect naming-convention
```

Slither reports each name that breaks the convention. Here it reports `Mint`. It accepts `maxSupply` for a public constant, since that name is also the name of a getter function.

See also: [Conformance to Solidity naming conventions](https://github.com/crytic/slither/wiki/Detector-Documentation#conformance-to-solidity-naming-conventions)
