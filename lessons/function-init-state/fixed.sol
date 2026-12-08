// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Pricing {
    uint256 public price = 1 ether;
    uint256 public fee;

    constructor() {
        fee = price / 100;
    }
}
