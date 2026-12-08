# arbitrary-send-eth: Sending Ether anywhere

English | [日本語](README.ja.md)

In `vulnerable.sol`, anyone can pass any address as `recipient` and send away the contract's balance.
`fixed.sol` always sends to `owner`, and only `owner` may call it.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/arbitrary-send-eth/vulnerable.sol --detect arbitrary-send-eth
slither lessons/arbitrary-send-eth/fixed.sol --detect arbitrary-send-eth
```

A warning that goes away does not prove the whole payment logic is safe.

See also: [Functions that send Ether to arbitrary destinations](https://github.com/crytic/slither/wiki/Detector-Documentation#functions-that-send-ether-to-arbitrary-destinations)
