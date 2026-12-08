# boolean-cst: || true

English | [日本語](README.ja.md)

`withdraw` checks `msg.sender == owner || true`. Because of `|| true`, the whole condition is always true, and anyone can empty the treasury.
Code like this is often left over from testing, where someone wanted to skip the check for a while.
`fixed.sol` removes `|| true`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/boolean-cst/vulnerable.sol --detect boolean-cst
slither lessons/boolean-cst/fixed.sol --detect boolean-cst
```

A `true` or `false` written directly in a condition is almost always a mistake. `while (true)` is a common exception that the detector does not report.

See also: [Misuse of a Boolean constant](https://github.com/crytic/slither/wiki/Detector-Documentation#misuse-of-a-boolean-constant)
