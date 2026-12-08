# low-level-calls: Calling a token by hand

English | [日本語](README.ja.md)

`pay` calls the token with `call` and a hand-written signature string.
A low-level call skips the checks Solidity normally does. A call to an address with no code succeeds, so if `token` is wrong, `pay` reports success while nothing is sent. A typo in the signature string is not caught by the compiler either.
`fixed.sol` calls the token through the `IERC20` interface.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/low-level-calls/vulnerable.sol --detect low-level-calls
slither lessons/low-level-calls/fixed.sol --detect low-level-calls
```

Some code needs `call`, for example to send Ether. Slither reports every low-level call so that each one gets a second look.

See also: [Low-level calls](https://github.com/crytic/slither/wiki/Detector-Documentation#low-level-calls)
