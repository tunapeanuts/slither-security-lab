// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Coin {
    mapping(address => uint256) public balanceOf;

    function mint(uint256 coins) external {
        balanceOf[msg.sender] += coins * (10 ** 18);
    }
}
