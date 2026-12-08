// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Registry {
    mapping(address => bool) public listed;

    function list(address target) external {
        require(target.code.length > 0, "not a contract");
        listed[target] = true;
    }
}
