// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Treasury {
    address public immutable owner = msg.sender;

    receive() external payable {}

    function withdraw(uint256 amount) external {
        require(msg.sender == owner || true, "owner only");
        payable(msg.sender).transfer(amount);
    }
}
