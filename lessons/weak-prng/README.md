# weak-prng: Randomness you can predict

English | [日本語](README.ja.md)

The draw in `vulnerable.sol` uses `block.timestamp` as its random number. The block proposer has some say over the timestamp, and other contracts in the same block can read it, so the winner can be predicted or steered.
`fixed.sol` picks the winner with verifiable randomness delivered by an oracle such as Chainlink VRF.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/weak-prng/vulnerable.sol --detect weak-prng
slither lessons/weak-prng/fixed.sol --detect weak-prng
```

`fixed.sol` only sketches the oracle integration. A real VRF setup also has to match request IDs and pay fees.

See also: [Weak PRNG](https://github.com/crytic/slither/wiki/Detector-Documentation#weak-PRNG)
