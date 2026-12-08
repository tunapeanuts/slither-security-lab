// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Crowdfund {
    uint256 public constant GOAL = 10 ether;
    bool public reached;

    function contribute() external payable {
        if (address(this).balance == GOAL) {
            reached = true;
        }
    }
}
