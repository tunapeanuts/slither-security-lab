# erc20-interface: A transfer that returns nothing

English | [日本語](README.ja.md)

ERC-20 says `transfer` returns a `bool`. `Coin.transfer` in `vulnerable.sol` returns nothing.
A contract that calls `Coin` through the standard `IERC20` interface expects 32 bytes back. Since solc 0.4.22 such a call reverts when nothing comes back, so `Coin` cannot be used with that contract at all.
`fixed.sol` returns `true`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/erc20-interface/vulnerable.sol --detect erc20-interface
slither lessons/erc20-interface/fixed.sol --detect erc20-interface
```

Some widely used tokens, such as USDT on Ethereum, have this problem. Libraries like OpenZeppelin's SafeERC20 exist to handle them.

See also: [Incorrect erc20 interface](https://github.com/crytic/slither/wiki/Detector-Documentation#incorrect-erc20-interface)
