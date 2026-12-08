# gelato-unprotected-randomness: Drawing again and again

English | [日本語](README.ja.md)

`Lottery` gets random numbers from Gelato VRF. Anyone can call `draw`, and each call asks for a new random number, which picks a new winner.
A player who does not like the result can call `draw` again and again until they win.
`fixed.sol` lets only the owner call `draw`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/gelato-unprotected-randomness/vulnerable.sol --detect gelato-unprotected-randomness
slither lessons/gelato-unprotected-randomness/fixed.sol --detect gelato-unprotected-randomness
```

`GelatoVRFConsumerBase` in the file is a simplified stand-in for Gelato's real contract. It keeps only what this lesson needs.

See also: [Gelato unprotected randomness](https://github.com/crytic/slither/wiki/Detector-Documentation#gelato-unprotected-randomness)
