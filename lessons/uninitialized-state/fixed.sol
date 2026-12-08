// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Tips {
    address payable public treasury;
    uint256 public collected;

    constructor(address payable treasury_) {
        treasury = treasury_;
    }

    function tip() external payable {
        collected += msg.value;
    }

    function sweep() external {
        uint256 amount = collected;
        collected = 0;
        treasury.transfer(amount);
    }
}
