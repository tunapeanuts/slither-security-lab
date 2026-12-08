// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Sale {
    uint256 public constant PRICE = 0.01 ether;
    uint256 public sold;

    function buy() external payable {
        require(msg.value == PRICE, "wrong price");
        sold += 1;
    }
}
