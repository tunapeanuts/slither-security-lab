# Challenge Medium 1: Payroll

English | [日本語](README.ja.md)

`Payroll.sol` pays a team.
The owner funds the contract, sets each employee's monthly salary and logs the days they work.
Employees withdraw their pay for those days.

Before it goes live, audit it with Slither. Nothing tells you which detectors to use.

1. **Find.** Run every detector with `slither Payroll.sol` and pick out the findings that Slither rates Medium. Name their detectors with `answer NAME…`.
2. **Fix.** The lab gives you a copy of the file to change. Open it with `edit`, or in any editor at `.slither-lab-work/medium-1/Payroll.sol`. The step clears when `slither Payroll.sol` reports no Medium findings and `setSalary`, `logDays` and `withdraw` are still there.

Findings rated Low or lower may stay. Once the fix step clears, `solution` shows a model fix with notes, and Tab switches between it and yours.

## Hints

- Each finding starts with a `Detector: NAME` line. `help NAME` shows its impact.
- Integer division drops the remainder, so the order of the operations matters.
- One change can clear more than one finding.
- Every Medium detector here was taught in Basics or Medium. Their lessons show the usual fix.
