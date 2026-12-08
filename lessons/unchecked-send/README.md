# unchecked-send: A refund that can vanish

English | [日本語](README.ja.md)

`refund` sets what is owed to zero and then pays with `send`.
`send` does not revert when the payment fails. It returns `false`. A failure happens, for example, when the receiver is a contract that rejects the payment or needs more than the 2300 gas `send` forwards.
The code ignores that `false`, so the record is gone and the Ether stays in the contract.
`fixed.sol` checks the result with `require`, which also undoes the reset of the record.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/unchecked-send/vulnerable.sol --detect unchecked-send
slither lessons/unchecked-send/fixed.sol --detect unchecked-send
```

unchecked-lowlevel in Basics is about `call`. `send` fails in the same quiet way.

See also: [Unchecked Send](https://github.com/crytic/slither/wiki/Detector-Documentation#unchecked-send)
