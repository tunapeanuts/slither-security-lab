# assembly: Assembly you do not need

English | [日本語](README.ja.md)

`list` uses inline assembly to read `extcodesize`.
The compiler does not check what assembly does, so every assembly block is code that readers and auditors have to verify by hand. Since solc 0.8.0, `target.code.length` gives the same value in plain Solidity.
`fixed.sol` uses `target.code.length`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/assembly/vulnerable.sol --detect assembly
slither lessons/assembly/fixed.sol --detect assembly
```

A contract's code size is zero while its constructor is running, so this check does not prove the address is not a contract.

See also: [Assembly usage](https://github.com/crytic/slither/wiki/Detector-Documentation#assembly-usage)
