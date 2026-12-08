// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.4.26;

contract Payout {
    function share(uint256 total, bool bonus) public pure returns (uint256) {
        uint256 extra = 0;
        if (bonus) {
            extra = total / 10;
        }
        return total / 2 + extra;
    }
}
