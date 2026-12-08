// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface FeedRegistryInterface {
    function latestRoundData(address base, address quote)
        external
        view
        returns (uint80, int256, uint256, uint256, uint80);
}

contract Pricing {
    FeedRegistryInterface public immutable registry;
    address public immutable base;
    address public immutable quote;

    constructor(
        FeedRegistryInterface registry_,
        address base_,
        address quote_
    ) {
        registry = registry_;
        base = base_;
        quote = quote_;
    }

    function price() external view returns (uint256) {
        (, int256 answer, , uint256 updatedAt, ) =
            registry.latestRoundData(base, quote);
        require(answer > 0, "bad price");
        require(block.timestamp - updatedAt <= 1 hours, "price too old");
        return uint256(answer);
    }
}
