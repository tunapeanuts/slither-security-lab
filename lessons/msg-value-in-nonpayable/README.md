# msg-value-in-nonpayable: A fee nobody can pay

English | [日本語](README.ja.md)

`join()` calls `_chargeFee()`, which requires `msg.value` to equal the fee.
But `join()` is not `payable`, so a call that sends Ether is rejected and `msg.value` is always 0. Nobody can ever join.
`fixed.sol` marks `join()` as `payable`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/msg-value-in-nonpayable/vulnerable.sol --detect msg-value-in-nonpayable
slither lessons/msg-value-in-nonpayable/fixed.sol --detect msg-value-in-nonpayable
```

solc rejects `msg.value` in a public function that is not `payable`, but not in an internal function like `_chargeFee()`. Slither follows the calls back to the public entry points.

See also: [msg.value used in functions unreachable from payable entry points](https://github.com/crytic/slither/wiki/Detector-Documentation#msgvalue-in-nonpayable)
