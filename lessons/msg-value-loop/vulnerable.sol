// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Gifts {
    mapping(address => uint256) public credit;

    function giveAll(address[] calldata friends) external payable {
        for (uint256 i = 0; i < friends.length; i++) {
            credit[friends[i]] += msg.value;
        }
    }

    function claim() external {
        uint256 amount = credit[msg.sender];
        credit[msg.sender] = 0;
        payable(msg.sender).transfer(amount);
    }
}
