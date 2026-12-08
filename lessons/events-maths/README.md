# events-maths: A silent change of fee

English | [日本語](README.ja.md)

`setFee` changes the fee every trade pays but emits no event.
Users and interfaces cannot easily notice that the fee went up, and they keep trading at a price they did not expect.
`fixed.sol` emits `FeeChanged` with the old and new fee.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/events-maths/vulnerable.sol --detect events-maths
slither lessons/events-maths/fixed.sol --detect events-maths
```

events-access is about who is in control, events-maths about numbers used in calculations. Both rely on events so that people can follow changes.

See also: [Missing events arithmetic](https://github.com/crytic/slither/wiki/Detector-Documentation#missing-events-arithmetic)
