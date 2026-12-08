// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Exchange {
    uint256 public constant FEE_BPS = 30;
    mapping(address => uint256) public balanceOf;
    uint256 public fees;

    function deposit() external payable {
        balanceOf[msg.sender] += msg.value;
    }

    function pay(address to, uint256 amount) external {
        uint256 fee = amount / 10_000 * FEE_BPS;
        balanceOf[msg.sender] -= amount;
        balanceOf[to] += amount - fee;
        fees += fee;
    }
}
