# Challenge High 2: Raffle

English | [日本語](README.ja.md)

`Raffle.sol` is a raffle.
Players buy tickets for themselves or their friends.
The owner draws a winner, who takes the whole pot, and then closes the raffle.

Before it goes live, audit it with Slither. Nothing tells you which detectors to use.

1. **Find.** Run every detector with `slither Raffle.sol` and pick out the findings that Slither rates High. Name their detectors with `answer NAME…`.
2. **Fix.** The lab gives you a copy of the file to change. Open it with `edit`, or in any editor at `.slither-lab-work/high-2/Raffle.sol`. The step clears when `slither Raffle.sol` reports no High findings and `buyTickets`, `draw` and `close` are still there.

Findings rated Medium or lower may stay. Once the fix step clears, `solution` shows a model fix with notes, and Tab switches between it and yours.

## Hints

- Each finding starts with a `Detector: NAME` line. `help NAME` shows its impact.
- Think about what one payment buys when `holders` lists many addresses.
- weak-prng cannot be fixed inside the contract alone. The lesson takes the number from an oracle, and `draw` may take it as an argument.
- Every High detector here was taught in Basics or High. Their lessons show the usual fix.
