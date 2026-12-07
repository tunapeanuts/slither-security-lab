// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Treasury {
    address public owner;

    constructor() payable {
        owner = msg.sender;
    }

    function withdraw() external {
        require(msg.sender == owner, "owner only");
        payable(owner).transfer(address(this).balance);
    }
}
