# chainlink-feed-registry: A registry only on mainnet

English | [日本語](README.ja.md)

`Pricing` reads prices through Chainlink's Feed Registry.
The Feed Registry exists only on Ethereum mainnet. Deployed on another chain, the contract has no registry to call and cannot get a price.
`fixed.sol` reads a single price feed directly with `AggregatorV3Interface`, which works on every chain Chainlink supports.

From the repository root, run `export SOLC_VERSION=0.8.20` once, then try:

```sh
slither lessons/chainlink-feed-registry/vulnerable.sol --detect chainlink-feed-registry
slither lessons/chainlink-feed-registry/fixed.sol --detect chainlink-feed-registry
```

`FeedRegistryInterface` is written out in the file. The detector recognizes it by the interface name.

See also: [Chainlink Feed Registry usage](https://github.com/crytic/slither/wiki/Detector-Documentation#chainlink-feed-registry-usage)
