// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Ownable {
    address public owner = msg.sender;

    modifier onlyOwner() {
        require(msg.sender == owner, "owner only");
        _;
    }
}
