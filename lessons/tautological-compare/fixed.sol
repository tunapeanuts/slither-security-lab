// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract TimeLock {
    mapping(address => uint256) public balanceOf;
    mapping(address => uint256) public unlockAt;

    function deposit(uint256 lockFor) external payable {
        balanceOf[msg.sender] += msg.value;
        unlockAt[msg.sender] = block.timestamp + lockFor;
    }

    function withdraw() external {
        uint256 unlock = unlockAt[msg.sender];
        require(unlock <= block.timestamp, "still locked");
        uint256 amount = balanceOf[msg.sender];
        balanceOf[msg.sender] = 0;
        payable(msg.sender).transfer(amount);
    }
}
