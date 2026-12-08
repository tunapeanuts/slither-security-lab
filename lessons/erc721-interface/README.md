# erc721-interface: An NFT that looks like ERC-20

English | [日本語](README.ja.md)

ERC-721 says `approve` and `transferFrom` return nothing. In `vulnerable.sol` both return a `bool`, as if copied from ERC-20.
`transferFrom(address,address,uint256)` has the same selector in ERC-20 and ERC-721. A contract that tells the two apart by whether `transferFrom` returns `true` will treat `Art` as an ERC-20 token and handle the token ID as an amount.
`fixed.sol` removes the return values.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/erc721-interface/vulnerable.sol --detect erc721-interface
slither lessons/erc721-interface/fixed.sol --detect erc721-interface
```

Slither reports each function that does not match, so the vulnerable file gives two results.

See also: [Incorrect erc721 interface](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-erc721-interface)
