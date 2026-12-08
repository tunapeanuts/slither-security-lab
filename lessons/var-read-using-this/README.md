# var-read-using-this: Calling yourself to read a variable

English | [日本語](README.ja.md)

`withdraw` reads `this.owner()`. `this.` turns the read into an external call from the contract to itself, which costs far more gas than reading `owner` directly.
The result is the same, so the call is pure overhead.
`fixed.sol` reads `owner`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/var-read-using-this/vulnerable.sol --detect var-read-using-this
slither lessons/var-read-using-this/fixed.sol --detect var-read-using-this
```

`this.f()` also changes `msg.sender` to the contract itself inside `f`. For a getter that does not matter, but for other functions it can change the result.

See also: [Public variable read in external context](https://github.com/crytic/slither/wiki/Detector-Documentation#public-variable-read-in-external-context)
