// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Treasury {
    address public owner;

    constructor() payable {
        owner = msg.sender;
    }

    function pay(address payable recipient) external {
        recipient.transfer(address(this).balance);
    }
}
