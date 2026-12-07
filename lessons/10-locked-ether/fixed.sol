// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract DonationBox {
    address public immutable owner;

    event Donated(address indexed from, uint256 amount);

    constructor() {
        owner = msg.sender;
    }

    function donate() external payable {
        emit Donated(msg.sender, msg.value);
    }

    function withdraw() external {
        require(msg.sender == owner, "owner only");
        payable(owner).transfer(address(this).balance);
    }
}
