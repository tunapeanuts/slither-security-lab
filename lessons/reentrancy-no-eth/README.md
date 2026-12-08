# reentrancy-no-eth: Reentrancy without Ether

English | [日本語](README.ja.md)

`withdraw` in `vulnerable.sol` sends the tokens first and only then sets the balance to zero.
Some tokens call the receiver during `transfer`, for example ERC-777 tokens with their `tokensReceived` hook. The receiver can call `withdraw` again while its balance is still unchanged, and withdraw the same amount again and again.
`fixed.sol` sets the balance to zero before the transfer.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/reentrancy-no-eth/vulnerable.sol --detect reentrancy-no-eth
slither lessons/reentrancy-no-eth/fixed.sol --detect reentrancy-no-eth
```

Reentrancy needs no Ether. Any external call can hand control to someone else. This is the same pattern as reentrancy-eth in Basics.

See also: [Reentrancy vulnerabilities](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities-2)
