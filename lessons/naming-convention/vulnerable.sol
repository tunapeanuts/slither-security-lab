// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Token {
    uint256 public constant maxSupply = 1_000_000 ether;
    uint256 public totalSupply;
    mapping(address => uint256) public balanceOf;

    function Mint(address to, uint256 amount) external {
        require(totalSupply + amount <= maxSupply, "cap reached");
        totalSupply += amount;
        balanceOf[to] += amount;
    }
}
