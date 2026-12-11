# Challenge Medium 2: Market

English | [日本語](README.ja.md)

`Market.sol` is a private market.
A seller lists an item for a price in tokens and chooses who may buy it.
The market keeps a 1% fee, which the owner withdraws before closing the market.

Before it goes live, audit it with Slither. Nothing tells you which detectors to use.

1. **Find.** Run every detector with `slither Market.sol` and pick out the findings that Slither rates Medium. Name their detectors with `answer NAME…`.
2. **Fix.** The lab gives you a copy of the file to change. Open it with `edit`, or in any editor at `.slither-lab-work/medium-2/Market.sol`. The step clears when `slither Market.sol` reports no Medium findings and `list`, `allow`, `cancel`, `buy`, `withdrawFees` and `close` are still there.

Findings rated Low or lower may stay. Once the fix step clears, `solution` shows a model fix with notes, and Tab switches between it and yours.

## Hints

- Each finding starts with a `Detector: NAME` line. `help NAME` shows its impact.
- `delete` on a struct leaves its mappings as they were. Think about an item that is listed, cancelled and listed again.
- Anyone can send tokens to a contract.
- Every Medium detector here was taught in Basics or Medium. Their lessons show the usual fix.
