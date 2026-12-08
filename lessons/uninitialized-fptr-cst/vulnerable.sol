// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.4.22;

contract Setup {
    function(uint256) internal returns (uint256) private rule;
    uint256 public limit;

    constructor(uint256 base) public {
        limit = rule(base);
        rule = doubled;
    }

    function doubled(uint256 x) internal returns (uint256) {
        return x * 2;
    }
}
