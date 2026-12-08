// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Refunds {
    mapping(address => uint256) public owed;

    function deposit() external payable {
        owed[msg.sender] += msg.value;
    }

    function refund() external {
        uint256 amount = owed[msg.sender];
        owed[msg.sender] = 0;
        require(payable(msg.sender).send(amount), "send failed");
    }
}
