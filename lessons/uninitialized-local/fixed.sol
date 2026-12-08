// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Payroll {
    mapping(address => address) public payoutAddress;

    function setPayoutAddress(address to) external {
        payoutAddress[msg.sender] = to;
    }

    function pay(address employee) external payable {
        address to = employee;
        if (payoutAddress[employee] != address(0)) {
            to = payoutAddress[employee];
        }
        payable(to).transfer(msg.value);
    }
}
