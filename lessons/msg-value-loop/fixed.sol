// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Gifts {
    mapping(address => uint256) public credit;

    function giveAll(address[] calldata friends, uint256[] calldata amounts)
        external
        payable
    {
        require(friends.length == amounts.length, "length mismatch");
        uint256 total = 0;
        for (uint256 i = 0; i < friends.length; i++) {
            credit[friends[i]] += amounts[i];
            total += amounts[i];
        }
        require(total == msg.value, "wrong value");
    }

    function claim() external {
        uint256 amount = credit[msg.sender];
        credit[msg.sender] = 0;
        payable(msg.sender).transfer(amount);
    }
}
