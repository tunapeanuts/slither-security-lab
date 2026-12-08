# encode-packed-collision: Two names, one hash

English | [日本語](README.ja.md)

`register` uses the hash of `abi.encodePacked(first, last)` as the id.
Packed encoding simply joins the strings, so ("ab", "c") and ("a", "bc") give the same bytes and the same id. Someone who registers a name split at a different place first blocks yours.
`fixed.sol` uses `abi.encode`, which records the length of each string.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/encode-packed-collision/vulnerable.sol --detect encode-packed-collision
slither lessons/encode-packed-collision/fixed.sol --detect encode-packed-collision
```

The problem needs two or more dynamic arguments such as `string`, `bytes` or arrays. With only one, `abi.encodePacked` cannot collide this way.

See also: [ABI encodePacked Collision](https://github.com/crytic/slither/wiki/Detector-Documentation#abi-encodePacked-collision)
