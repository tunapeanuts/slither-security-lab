# Challenge High 1: Crowdfund

English | [日本語](README.ja.md)

`Crowdfund.sol` is a crowdfunding contract.
Backers pledge Ether until the deadline. If the goal is met, the creator claims it; if not, backers take their pledges back.
The creator also pays backers a reward in tokens.

Before it goes live, audit it with Slither. Nothing tells you which detectors to use.

1. **Find.** Run every detector with `slither Crowdfund.sol` and pick out the findings that Slither rates High. Name their detectors with `answer NAME…`.
2. **Fix.** The lab gives you a copy of the file to change. Open it with `edit`, or in any editor at `.slither-lab-work/high-1/Crowdfund.sol`. The step clears when `slither Crowdfund.sol` reports no High findings and `pledge`, `claim`, `refund` and `sendReward` are still there.

Findings rated Medium or lower may stay. Once the fix step clears, `solution` shows a model fix with notes, and Tab switches between it and yours.

## Hints

- Each finding starts with a `Detector: NAME` line. `help NAME` shows its impact.
- One change can clear more than one finding.
- Every High detector here was taught in Basics or High. Their lessons show the usual fix.
