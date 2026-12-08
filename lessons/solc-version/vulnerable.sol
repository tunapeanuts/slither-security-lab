// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Counter {
    uint256 public count;

    function increment() external {
        count += 1;
    }
}
