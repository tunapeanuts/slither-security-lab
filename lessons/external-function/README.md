# external-function: public where external would do

English | [日本語](README.ja.md)

`drop` is `public` and takes `address[] memory users`. Nothing inside the contract calls it.
Up to solc 0.6.8, a `public` function had to copy an array argument from the call data into memory, which costs gas for every element. An `external` function can read it in place with `calldata`.
`fixed.sol` makes `drop` `external` and `users` `calldata`.

This lesson needs solc 0.5.17 (`solc-select install 0.5.17`).
From the repository root, run `export SOLC_VERSION=0.5.17` once, then try:

```sh
slither lessons/external-function/vulnerable.sol --detect external-function
slither lessons/external-function/fixed.sol --detect external-function
```

From solc 0.6.9, `public` functions can take `calldata` arguments too, so Slither checks this only for older compilers. This lesson uses solc 0.5.17.

See also: [Public function that could be declared external](https://github.com/crytic/slither/wiki/Detector-Documentation#public-function-that-could-be-declared-external)
