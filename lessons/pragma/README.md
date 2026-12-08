# pragma: Two files, two versions

English | [日本語](README.ja.md)

`vulnerable.sol` says `^0.8.0`, any 0.8 compiler, but it imports `Ownable.sol`, which requires exactly 0.8.20.
The two files make different promises. A reader of `vulnerable.sol` expects it to build with any 0.8 compiler, yet only 0.8.20 works, and checks that rely on the pragma give different answers for each file.
`fixed.sol` uses `0.8.20`, the same as `Ownable.sol`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/pragma/vulnerable.sol --detect pragma
slither lessons/pragma/fixed.sol --detect pragma
```

This lesson has three files: `vulnerable.sol`, `fixed.sol` and the shared `Ownable.sol`. Use `cat Ownable.sol` to see it.

See also: [Different pragma directives are used](https://github.com/crytic/slither/wiki/Detector-Documentation#different-pragma-directives-are-used)
