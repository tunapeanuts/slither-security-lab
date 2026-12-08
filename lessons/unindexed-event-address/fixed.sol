// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Bank {
    mapping(address => uint256) public balanceOf;

    event Deposited(address indexed user, uint256 amount);

    function deposit() external payable {
        balanceOf[msg.sender] += msg.value;
        emit Deposited(msg.sender, msg.value);
    }
}
