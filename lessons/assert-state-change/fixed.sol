// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Tickets {
    uint256 public sold;
    uint256 public constant MAX = 100;

    function buy() external payable {
        require(msg.value == 0.01 ether, "wrong price");
        require(sold < MAX, "sold out");
        sold += 1;
    }
}
