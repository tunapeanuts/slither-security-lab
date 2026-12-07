# 01 Read your first finding

English | [日本語](README.ja.md)

This lesson shows how Slither reports authorization based on `tx.origin`.
The target files `vulnerable.sol` and `fixed.sol` differ in one word of the authorization check.

## Read the code first

Line 12 of `vulnerable.sol` checks `tx.origin == owner`, and line 13 sends Ether to `msg.sender`.
When the owner calls another contract and that contract calls `OriginWallet.withdraw()`, the values are:

```text
owner → calling contract → OriginWallet.withdraw()
tx.origin  = owner
msg.sender = calling contract
```

The check on line 12 passes, and line 13 sends the Ether to the calling contract.
`fixed.sol` changes line 12 to `msg.sender == owner`, which rejects this call path.

## 1. Find the detector

Run this from the repository root.

```sh
export SOLC_VERSION=0.8.20
slither --list-detectors | grep tx-origin
```

When you try the commands in your own shell, run the `export` once first. `./lab` sets it for each lesson.

In the list, `tx-origin` is the detector's name, and `Medium` is its impact and confidence.

## 2. Analyze the vulnerable version

```sh
slither lessons/01-tx-origin/vulnerable.sol --detect tx-origin
```

`--detect tx-origin` runs only that one detector.
`'solc ...' running` is a log of Slither calling the compiler; nothing is deployed and no Ether moves.

In the output, `vulnerable.sol#11-15` is the function the warning is about, and `vulnerable.sol#12` is the authorization check at fault.
`uses tx.origin for authorization` is the reason Slither gives.
The final `1 contracts with 1 detectors), 1 result(s) found` means one contract was checked with one detector and one warning came out.

## 3. Analyze the fixed version

```sh
diff -u lessons/01-tx-origin/vulnerable.sol lessons/01-tx-origin/fixed.sol
slither lessons/01-tx-origin/fixed.sol --detect tx-origin
```

`diff` prints the lines that differ, so it exits with `1` when the files differ.
`0 result(s) found` on the fixed version means the `tx-origin` detector raised no warning.
It says nothing about other detectors, or about whether the contract can really be attacked.

See also: [tx.origin in the Detector Documentation](https://github.com/crytic/slither/wiki/Detector-Documentation#dangerous-usage-of-txorigin)
From Solidity: [tx.origin in Security Considerations](https://docs.soliditylang.org/en/latest/security-considerations.html#tx-origin)
