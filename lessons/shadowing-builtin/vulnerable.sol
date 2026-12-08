// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Bank {
    address public immutable owner = msg.sender;

    event CheckFailed(string message);

    receive() external payable {}

    function sweep() external {
        require(msg.sender == owner, "owner only");
        payable(msg.sender).transfer(address(this).balance);
    }

    function require(bool condition, string memory message) internal {
        if (!condition) {
            emit CheckFailed(message);
        }
    }
}
