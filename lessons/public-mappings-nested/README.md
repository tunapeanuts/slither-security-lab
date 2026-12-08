# public-mappings-nested: A getter you can't trust

English | [日本語](README.ja.md)

`listings` is a public mapping of a struct that holds another struct.
Before solc 0.5, the getter solc generated for such a mapping could return [incorrect values](https://github.com/ethereum/solidity/issues/5520), so callers may read the wrong price.
`fixed.sol` makes the mapping internal and adds `listing()`, which returns each field explicitly.

This lesson needs solc 0.4.26 (`solc-select install 0.4.26`).
From the repository root, run `export SOLC_VERSION=0.4.26` once, then try:

```sh
slither lessons/public-mappings-nested/vulnerable.sol --detect public-mappings-nested
slither lessons/public-mappings-nested/fixed.sol --detect public-mappings-nested
```

Moving to solc 0.5 or later also fixes it. This lesson stays on solc 0.4.26 to show a fix in the code itself.

See also: [Public mappings with nested variables](https://github.com/crytic/slither/wiki/Detector-Documentation#public-mappings-with-nested-variables)
