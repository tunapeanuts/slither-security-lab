// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract OriginWallet {
    address public owner;

    constructor() payable {
        owner = msg.sender;
    }

    function withdraw() external {
        require(msg.sender == owner, "owner only");
        (bool sent, ) = payable(msg.sender).call{value: address(this).balance}("");
        require(sent, "transfer failed");
    }
}
