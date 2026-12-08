// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface AggregatorV3Interface {
    function latestRoundData()
        external
        view
        returns (uint80, int256, uint256, uint256, uint80);
}

contract Pricing {
    AggregatorV3Interface public immutable feed;

    constructor(AggregatorV3Interface feed_) {
        feed = feed_;
    }

    function price() external view returns (uint256) {
        (, int256 answer, , uint256 updatedAt, ) =
            feed.latestRoundData();
        require(answer > 0, "bad price");
        require(block.timestamp - updatedAt <= 1 hours, "price too old");
        return uint256(answer);
    }
}
