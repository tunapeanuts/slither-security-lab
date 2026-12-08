# suicidal: A contract anyone can destroy

English | [日本語](README.ja.md)

`close()` in `vulnerable.sol` runs `selfdestruct` without checking the caller, so anyone can destroy the contract and take its balance.
`fixed.sol` lets only `owner` call it and always sends the balance to `owner`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/suicidal/vulnerable.sol --detect suicidal
slither lessons/suicidal/fixed.sol --detect suicidal
```

Since 0.8.18, solc warns that `selfdestruct` is deprecated. After the Cancun upgrade (EIP-6780) the code may no longer be removed, but the balance can still be sent to anyone.

See also: [Functions allowing anyone to destruct the contract](https://github.com/crytic/slither/wiki/Detector-Documentation#suicidal)
