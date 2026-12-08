// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Faucet {
    uint256 private maxPerCall = 0.1 ether;

    receive() external payable {}

    function drip(uint256 amount) external {
        require(amount <= maxPerCall, "too much");
        payable(msg.sender).transfer(amount);
    }
}
