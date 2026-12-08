# arbitrary-send-erc20: Pulling tokens from someone else

English | [日本語](README.ja.md)

`deposit` in `vulnerable.sol` pulls tokens with `transferFrom(from, …)` from a `from` the caller chooses, but credits the deposit to `msg.sender`.
Anyone who has approved `Pool` can have their tokens taken and counted as someone else's deposit.
`fixed.sol` always pulls from `msg.sender`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/arbitrary-send-erc20/vulnerable.sol --detect arbitrary-send-erc20
slither lessons/arbitrary-send-erc20/fixed.sol --detect arbitrary-send-erc20
```

Approvals are often for an unlimited amount, so one function like this puts every approved wallet at risk.

See also: [transferFrom uses arbitrary `from`](https://github.com/crytic/slither/wiki/Detector-Documentation#arbitrary-from-in-transferfrom)
