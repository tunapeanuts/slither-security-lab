# boolean-equal: == false

English | [日本語](README.ja.md)

`buy` checks `paused == false`. Comparing a `bool` with `true` or `false` gives the same result as using it directly, so `!paused` says the same thing more simply.
The code works, but extra comparisons make conditions harder to read, and a slip such as `= false` is easier to miss.
`fixed.sol` uses `!paused`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/boolean-equal/vulnerable.sol --detect boolean-equal
slither lessons/boolean-equal/fixed.sol --detect boolean-equal
```

Informational results are about readability and style. They are not bugs by themselves.

See also: [Boolean equality](https://github.com/crytic/slither/wiki/Detector-Documentation#boolean-equality)
