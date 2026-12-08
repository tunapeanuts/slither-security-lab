// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Treasury {
    /// @custom:security write-protection="onlyOwner()"
    address public owner = msg.sender;

    modifier onlyOwner() {
        require(msg.sender == owner, "owner only");
        _;
    }

    function transferOwnership(address newOwner) external onlyOwner {
        owner = newOwner;
    }

    function recoverOwnership(address newOwner) external onlyOwner {
        require(newOwner != address(0), "zero address");
        owner = newOwner;
    }
}
