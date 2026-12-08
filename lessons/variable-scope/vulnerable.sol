// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.4.26;

contract Payout {
    function share(uint256 total, bool bonus) public pure returns (uint256) {
        if (bonus) {
            uint256 extra = total / 10;
        }
        return total / 2 + extra;
    }
}
