// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Faucet {
    uint256 public constant DRIP = 1 ether;

    receive() external payable {}

    function drip() external {
        payable(msg.sender).transfer(DRIP);
    }
}
