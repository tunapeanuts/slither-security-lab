# Challenge Low 2: Airdrop

English | [日本語](README.ja.md)

`Airdrop.sol` hands out tokens.
Users register, and the owner then sends the same amount to everyone who registered.

Before it goes live, audit it with Slither. Nothing tells you which detectors to use.

1. **Find.** Run every detector with `slither Airdrop.sol` and pick out the findings that Slither rates Low. Name their detectors with `answer NAME…`.
2. **Fix.** The lab gives you a copy of the file to change. Open it with `edit`, or in any editor at `.slither-lab-work/low-2/Airdrop.sol`. The step clears when `slither Airdrop.sol` reports no Low findings and `register` and `airdrop` are still there.

Informational and Optimization findings may stay. Once the fix step clears, `solution` shows a model fix with notes, and Tab switches between it and yours.

## Hints

- Each finding starts with a `Detector: NAME` line. `help NAME` shows its impact.
- A modifier that does not run `_` should revert, not return quietly.
- For calls-loop, the lesson lets each recipient claim their share instead. A new function for that is fine.
- Every Low detector here was taught in Low. Their lessons show the usual fix.
