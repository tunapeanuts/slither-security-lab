// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Vault {
    address public owner;

    constructor() payable {
        owner = msg.sender;
    }

    function close() external {
        require(msg.sender == owner, "owner only");
        selfdestruct(payable(owner));
    }
}
