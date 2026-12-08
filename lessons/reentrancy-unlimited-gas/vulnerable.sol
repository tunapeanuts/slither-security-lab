// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Bank {
    mapping(address => uint256) public balanceOf;

    function deposit() external payable {
        balanceOf[msg.sender] += msg.value;
    }

    function withdraw() external {
        uint256 amount = balanceOf[msg.sender];
        payable(msg.sender).transfer(amount);
        balanceOf[msg.sender] = 0;
    }
}
