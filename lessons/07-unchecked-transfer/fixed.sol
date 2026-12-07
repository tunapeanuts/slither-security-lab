// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transfer(address to, uint256 amount) external returns (bool);
}

contract Payout {
    IERC20 public immutable token;
    mapping(address => uint256) public credits;

    constructor(IERC20 token_) {
        token = token_;
    }

    function claim() external {
        uint256 amount = credits[msg.sender];
        credits[msg.sender] = 0;
        require(token.transfer(msg.sender, amount), "transfer failed");
    }
}
