// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

/// The owner funds the contract, sets each employee's monthly salary and
/// logs the days they work. Employees withdraw their pay.
contract Payroll {
    address public owner;
    mapping(address => uint256) public monthlySalary;
    mapping(address => uint256) public unpaidDays;

    constructor() payable {
        owner = msg.sender;
    }

    receive() external payable {}

    // tx-origin: a contract the owner calls could set salaries in the
    // owner's name. Check the direct caller instead.
    function setSalary(address employee, uint256 salary) external {
        require(msg.sender == owner, "owner only");
        monthlySalary[employee] = salary;
    }

    function logDays(address employee, uint256 numDays) external {
        require(msg.sender == owner, "owner only");
        unpaidDays[employee] += numDays;
    }

    // divide-before-multiply: dividing first dropped the remainder of every
    // day's pay. Multiply first, then divide.
    // unchecked-send: when send failed, the days were already gone. Check
    // the result so the whole call reverts instead.
    function withdraw() external {
        uint256 numDays = unpaidDays[msg.sender];
        unpaidDays[msg.sender] = 0;
        uint256 amount = monthlySalary[msg.sender] * numDays / 30;
        require(payable(msg.sender).send(amount), "send failed");
    }
}
