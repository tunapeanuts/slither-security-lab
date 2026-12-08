// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract FlashSale {
    uint256 public immutable startBlock = block.number + 7200;
    mapping(address => bool) public bought;

    function buy() external payable {
        require(block.number <= startBlock + 3, "sale over");
        require(!bought[msg.sender] && msg.value == 0.1 ether, "one each");
        bought[msg.sender] = true;
    }
}
