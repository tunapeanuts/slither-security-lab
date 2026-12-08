# msg-value-loop: Counting msg.value again and again

English | [日本語](README.ja.md)

`giveAll` adds `msg.value` to each friend's credit inside a loop.
Send 1 ether with ten addresses and the contract records 10 ether of credit, which the friends can then claim out of other people's money.
`fixed.sol` takes an amount for each friend and checks that the amounts add up to `msg.value`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/msg-value-loop/vulnerable.sol --detect msg-value-loop
slither lessons/msg-value-loop/fixed.sol --detect msg-value-loop
```

`msg.value` stays the same for the whole call, however many times you read it.

See also: [msg.value inside a loop](https://github.com/crytic/slither/wiki/Detector-Documentation/#msgvalue-inside-a-loop)
