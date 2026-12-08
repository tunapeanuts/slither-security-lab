// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.5.17;

contract Airdrop {
    mapping(address => uint256) public balanceOf;

    function drop(address[] memory users, uint256 amount) public {
        for (uint256 i = 0; i < users.length; i++) {
            balanceOf[users[i]] += amount;
        }
    }
}
