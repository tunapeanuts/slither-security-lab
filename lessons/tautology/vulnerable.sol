// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Shop {
    address public immutable owner = msg.sender;
    uint256 public price = 1 ether;

    function setPrice(uint256 newPrice) external {
        require(msg.sender == owner, "owner only");
        require(newPrice >= 0, "price must be positive");
        price = newPrice;
    }

    function buy() external payable returns (uint256 items) {
        items = msg.value / price;
    }
}
