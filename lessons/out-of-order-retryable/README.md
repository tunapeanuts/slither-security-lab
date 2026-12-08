# out-of-order-retryable: Two messages to L2

English | [日本語](README.ja.md)

On Arbitrum, a contract on L1 sends work to L2 as retryable tickets. Each ticket runs on its own, and one can fail while another succeeds. A failed ticket can be retried later, so the order is not guaranteed either.
`exit` sends two tickets: `claimRewards`, then `unstake`. If `claimRewards` fails, for example for lack of gas, and `unstake` succeeds, the rewards are calculated on a stake that is already gone and are lost.
`fixed.sol` sends one ticket that calls `claimAndUnstake`, which does both in order on L2.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/out-of-order-retryable/vulnerable.sol --detect out-of-order-retryable
slither lessons/out-of-order-retryable/fixed.sol --detect out-of-order-retryable
```

Arbitrum's `IInbox` is written out in the file. The detector recognizes it by the function name `createRetryableTicket`.

See also: [Out-of-order retryable transactions](https://github.com/crytic/slither/wiki/Detector-Documentation#out-of-order-retryable-transactions)
