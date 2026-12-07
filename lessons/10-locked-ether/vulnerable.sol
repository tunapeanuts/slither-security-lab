// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract DonationBox {
    event Donated(address indexed from, uint256 amount);

    function donate() external payable {
        emit Donated(msg.sender, msg.value);
    }
}
