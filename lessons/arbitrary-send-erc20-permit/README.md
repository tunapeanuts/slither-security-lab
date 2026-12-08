# arbitrary-send-erc20-permit: Trusting permit too much

English | [日本語](README.ja.md)

`depositWithPermit` calls `permit` for `from` and then `transferFrom(from, …)`.
With a token that really implements `permit`, the signature protects `from`.
But some tokens, such as WETH, have no `permit` and a fallback function that accepts any call. There `permit` quietly succeeds, and anyone who approved `Pool` can be drained.
`fixed.sol` uses `msg.sender` for both `permit` and `transferFrom`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/arbitrary-send-erc20-permit/vulnerable.sol --detect arbitrary-send-erc20-permit
slither lessons/arbitrary-send-erc20-permit/fixed.sol --detect arbitrary-send-erc20-permit
```

Even with a real `permit`, someone who sees the signature in the mempool can send it first, and `vulnerable.sol` credits the deposit to them.

See also: [transferFrom uses arbitrary from with permit](https://github.com/crytic/slither/wiki/Detector-Documentation#arbitrary-from-in-transferfrom-used-with-permit)
