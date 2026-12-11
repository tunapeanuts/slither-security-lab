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

    function setSalary(address employee, uint256 salary) external {
        require(tx.origin == owner, "owner only");
        monthlySalary[employee] = salary;
    }

    function logDays(address employee, uint256 numDays) external {
        require(tx.origin == owner, "owner only");
        unpaidDays[employee] += numDays;
    }

    /// Pays the caller for their unpaid days, counting 30 days to a month.
    function withdraw() external {
        uint256 numDays = unpaidDays[msg.sender];
        unpaidDays[msg.sender] = 0;
        uint256 amount = monthlySalary[msg.sender] / 30 * numDays;
        payable(msg.sender).send(amount);
    }
}
