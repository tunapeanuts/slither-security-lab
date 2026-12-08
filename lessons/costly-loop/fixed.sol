// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Airdrop {
    mapping(address => uint256) public balanceOf;
    uint256 public totalDropped;

    function drop(address[] calldata users, uint256 amount) external {
        for (uint256 i = 0; i < users.length; i++) {
            balanceOf[users[i]] += amount;
        }
        totalDropped += amount * users.length;
    }
}
