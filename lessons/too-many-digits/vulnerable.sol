// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Faucet {
    uint256 public constant DRIP = 10000000000000000000;

    receive() external payable {}

    function drip() external {
        payable(msg.sender).transfer(DRIP);
    }
}
