# Challenge Low 1: Treasury

English | [日本語](README.ja.md)

`Treasury.sol` holds a protocol's fees.
The admin sets the fee rate and the collector who receives the funds, and can hand the admin role to someone else.

Before it goes live, audit it with Slither. Nothing tells you which detectors to use.

1. **Find.** Run every detector with `slither Treasury.sol` and pick out the findings that Slither rates Low. Name their detectors with `answer NAME…`.
2. **Fix.** The lab gives you a copy of the file to change. Open it with `edit`, or in any editor at `.slither-lab-work/low-1/Treasury.sol`. The step clears when `slither Treasury.sol` reports no Low findings and `setAdmin`, `setCollector`, `setFee` and `sweep` are still there.

Informational and Optimization findings may stay. Once the fix step clears, `solution` shows a model fix with notes, and Tab switches between it and yours.

## Hints

- Each finding starts with a `Detector: NAME` line. `help NAME` shows its impact.
- missing-zero-check also looks at the constructor.
- Every Low detector here was taught in Low. Their lessons show the usual fix.
