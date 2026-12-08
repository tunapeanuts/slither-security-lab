// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Vault {
    address public owner = msg.sender;

    modifier onlyOwner() {
        require(msg.sender == owner, "owner only");
        _;
    }

    function setOwner(address newOwner) external onlyOwner {
        owner = newOwner;
    }

    function withdraw() external onlyOwner {
        payable(owner).transfer(address(this).balance);
    }

    receive() external payable {}
}
