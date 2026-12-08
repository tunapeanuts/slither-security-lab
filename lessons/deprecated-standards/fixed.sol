// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.4.26;

contract Wallet {
    address public owner = msg.sender;

    function() public payable {}

    function withdraw(uint256 amount) public {
        require(msg.sender == owner, "owner only");
        msg.sender.transfer(amount);
    }

    function close() public {
        require(msg.sender == owner, "owner only");
        selfdestruct(owner);
    }
}
