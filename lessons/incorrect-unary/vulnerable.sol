// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.4.26;

contract Counter {
    mapping(address => uint256) public points;

    function addPoints(uint256 amount) public {
        points[msg.sender] =+ amount;
    }
}
