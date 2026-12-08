# reentrancy-balance: Paying once, buying twice

English | [日本語](README.ja.md)

`buy()` records the token balance, lets the buyer pay through a callback, and then checks that the balance grew by `PRICE`.
The buyer's `pay()` can call `buy()` again before paying. Each nested call records its own `before`, but a single payment at the end satisfies every check, so the buyer gets several items for one payment.
`fixed.sol` pulls the payment with `transferFrom` instead of trusting a callback.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/reentrancy-balance/vulnerable.sol --detect reentrancy-balance
slither lessons/reentrancy-balance/fixed.sol --detect reentrancy-balance
```

A balance read before an external call may be stale after it. Either move the funds yourself, or measure behind a reentrancy guard.

See also: [Reentrancy vulnerabilities leading to outdated balance checks](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities)
