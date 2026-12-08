// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Vault {
    address public owner = msg.sender;

    receive() external payable {}

    function withdraw() external {
        require(msg.sender == this.owner(), "owner only");
        payable(msg.sender).transfer(address(this).balance);
    }
}
