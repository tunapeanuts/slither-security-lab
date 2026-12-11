# Challenge Final: Vault

English | [日本語](README.ja.md)

`Vault.sol` is a token vault.
Users deposit tokens, and a keeper puts them to work: it lends them to a strategy and runs maintenance modules.
This is the last problem, and its findings come from all three levels.

Before it goes live, audit it with Slither. Nothing tells you which detectors to use.

1. **Find.** Run every detector with `slither Vault.sol` and pick out every finding that Slither rates High, Medium or Low. Name their detectors with `answer NAME…`.
2. **Fix.** The lab gives you a copy of the file to change. Open it with `edit`, or in any editor at `.slither-lab-work/final/Vault.sol`. The step clears when `slither Vault.sol` reports no High, Medium or Low findings and `depositFor`, `withdraw`, `lend`, `runModule` and `setKeeper` are still there.

Informational and Optimization findings may stay. Once the fix step clears, `solution` shows a model fix with notes, and Tab switches between it and yours.

## Hints

- Each finding starts with a `Detector: NAME` line. `help NAME` shows its impact.
- controlled-delegatecall stays as long as `delegatecall` goes to an address set from outside, even an `immutable` set in the constructor. The lesson used a plain call to a trusted contract.
- `depositFor` may still credit someone else. Whose tokens it takes is what matters.
- Every detector here was taught in an earlier chapter. Their lessons show the usual fix.
