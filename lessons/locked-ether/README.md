# locked-ether: Ether that can never leave

English | [日本語](README.ja.md)

`DonationBox` in `vulnerable.sol` can receive Ether but has no function that sends it out. Donations stay locked forever.
`fixed.sol` adds a `withdraw()` for `owner`.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/locked-ether/vulnerable.sol --detect locked-ether
slither lessons/locked-ether/fixed.sol --detect locked-ether
```

A contract that cannot be upgraded cannot gain a withdraw function after deployment.

See also: [Contracts that lock Ether](https://github.com/crytic/slither/wiki/Detector-Documentation#contracts-that-lock-ether)
