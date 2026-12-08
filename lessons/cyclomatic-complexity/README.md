# cyclomatic-complexity: Too many branches

English | [日本語](README.ja.md)

`cost` decides the price with 13 independent paths: a branch for each zone, each weight tier, and express delivery.
Cyclomatic complexity counts those paths. Above 11, a function is hard to read and hard to test completely, and bugs hide in paths nobody tried.
`fixed.sol` splits `cost` into `zonePrice` and `weightSurcharge`, and uses a table for the zone prices.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/cyclomatic-complexity/vulnerable.sol --detect cyclomatic-complexity
slither lessons/cyclomatic-complexity/fixed.sol --detect cyclomatic-complexity
```

11 is Slither's threshold. There is no exact line between simple and complex, but splitting long functions almost always helps.

See also: [Cyclomatic complexity](https://github.com/crytic/slither/wiki/Detector-Documentation#cyclomatic-complexity)
