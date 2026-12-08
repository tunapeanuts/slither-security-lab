# rtlo: Code that reads backwards

English | [日本語](README.ja.md)

Line 14 of `vulnerable.sol` hides the character U+202E (right-to-left override) inside a comment.
Editors and review pages that honor it show the arguments as `p ,h`, as if the player `p` wins the prize. The compiler reads `h, p`, so the house takes 90%.
`fixed.sol` has no hidden characters and passes the player first.

This lesson needs solc 0.5.17 (`solc-select install 0.5.17`).
From the repository root, run `export SOLC_VERSION=0.5.17` once, then try:

```sh
slither lessons/rtlo/vulnerable.sol --detect rtlo
slither lessons/rtlo/fixed.sol --detect rtlo
```

Inside `./lab`, `cat` and `less` show the character as `<U+202E>`.
solc 0.7.6 and later reject a comment that leaves an override open, so this lesson uses solc 0.5.17. A closed override can still disguise what a comment or string says.

See also: [Right-To-Left-Override control character is used](https://github.com/crytic/slither/wiki/Detector-Documentation#right-to-left-override-character)
