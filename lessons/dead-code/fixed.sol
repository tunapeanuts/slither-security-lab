// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Vault {
    address public immutable owner = msg.sender;

    receive() external payable {}

    function withdraw(uint256 amount) external {
        _checkOwner();
        payable(msg.sender).transfer(amount);
    }

    function _checkOwner() internal view {
        require(msg.sender == owner, "owner only");
    }
}
