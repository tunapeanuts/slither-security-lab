// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Members {
    address[] public members;

    function join() external {
        members.push(msg.sender);
    }

    function isMember(address who) external view returns (bool) {
        uint256 count = members.length;
        for (uint256 i = 0; i < count; i++) {
            if (members[i] == who) {
                return true;
            }
        }
        return false;
    }
}
