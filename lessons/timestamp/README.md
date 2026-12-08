# timestamp: A 30-second window

English | [日本語](README.ja.md)

The sale in `vulnerable.sol` is open for 30 seconds, measured with `block.timestamp`.
The block producer picks the timestamp, within limits. For a window this short, the choice of timestamp can decide whose purchase gets in.
`fixed.sol` measures the window in blocks with `block.number`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/timestamp/vulnerable.sol --detect timestamp
slither lessons/timestamp/fixed.sol --detect timestamp
```

Slither reports every comparison with `block.timestamp`. A difference of a few seconds rarely matters for a deadline days away, so many results of this detector are safe to accept.

See also: [Block timestamp](https://github.com/crytic/slither/wiki/Detector-Documentation#block-timestamp)
