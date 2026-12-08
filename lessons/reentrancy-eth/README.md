# reentrancy-eth: Follow the warning into the code

English | [日本語](README.ja.md)

`withdraw` sends Ether and only then sets the balance to zero.
If the recipient is a contract, it may call `withdraw` again before the balance is cleared.

## Steps

Run this from the repository root.

```sh
export SOLC_VERSION=0.8.20
slither lessons/reentrancy-eth/vulnerable.sol --detect reentrancy-eth
```

When you try the commands in your own shell, run the `export` once first. `./lab` sets it for each lesson.

Find, in the code, the external call the warning names and the state variable written after it.
`fixed.sol` updates the balance first.
If the transfer that follows fails, `require` reverts the whole call.

```sh
slither lessons/reentrancy-eth/fixed.sol --detect reentrancy-eth
```

A static analysis warning alone does not prove an attack works.
Confirm the call path with tests or by hand when it matters.

See also: [Detector Documentation](https://github.com/crytic/slither/wiki/Detector-Documentation#reentrancy-vulnerabilities-1)
