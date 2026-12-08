// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.4.22;

contract Token {
    address public owner;
    uint256 public totalSupply;

    constructor() public {
        owner = msg.sender;
    }

    function Token() public {
        owner = msg.sender;
        totalSupply = 1000000;
    }
}
