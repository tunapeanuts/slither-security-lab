// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Vault {
    address public immutable owner = msg.sender;

    modifier onlyOwner() {
        require(msg.sender == owner, "owner only");
        _;
    }

    function withdraw() external onlyOwner returns (uint256 amount) {
        amount = address(this).balance;
        payable(owner).transfer(amount);
    }

    receive() external payable {}
}
