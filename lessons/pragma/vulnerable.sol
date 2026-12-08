// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity ^0.8.0;

import "./Ownable.sol";

contract Vault is Ownable {
    receive() external payable {}

    function withdraw() external onlyOwner {
        payable(owner).transfer(address(this).balance);
    }
}
