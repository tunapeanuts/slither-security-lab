# cache-array-length: Reading length on every lap

English | [日本語](README.ja.md)

The loop in `isMember` checks `i < members.length` before every lap. `members` is in storage, so each check reads storage again.
The length does not change during the loop, so reading it once is enough.
`fixed.sol` copies the length into the local variable `count` before the loop.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/cache-array-length/vulnerable.sol --detect cache-array-length
slither lessons/cache-array-length/fixed.sol --detect cache-array-length
```

Only do this when the loop does not change the array. If the loop pushes or pops, the cached length would be wrong.

See also: [Cache array length](https://github.com/crytic/slither/wiki/Detector-Documentation#cache-array-length)
