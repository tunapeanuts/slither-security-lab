// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

library Percent {
    function percentOf(uint128 value, uint256 pct)
        internal
        pure
        returns (uint256)
    {
        return uint256(value) * pct / 100;
    }
}

using Percent for uint256;

contract Fees {
    function fee(uint256 amount) external pure returns (uint256) {
        return Percent.percentOf(uint128(amount), 3);
    }
}
