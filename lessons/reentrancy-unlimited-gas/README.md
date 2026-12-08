# reentrancy-unlimited-gas: Safe only thanks to 2300 gas

English | [日本語](README.ja.md)

`withdraw` sends Ether with `transfer` and only then sets the balance to zero, the same order as reentrancy-eth in Basics.
`transfer` forwards only 2300 gas, too little for the receiver to call `withdraw` again, so this code is safe today. But that safety depends on gas costs: if an upgrade makes storage writes cheaper, or the code switches to `call`, it becomes reentrancy-eth.
`fixed.sol` sets the balance to zero before sending.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/reentrancy-unlimited-gas/vulnerable.sol --detect reentrancy-unlimited-gas
slither lessons/reentrancy-unlimited-gas/fixed.sol --detect reentrancy-unlimited-gas
```

This has nearly happened: in 2019 the Constantinople upgrade was postponed because a planned gas change would have made code like this exploitable.

See also: [Reentrancy vulnerabilities](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities-5)
