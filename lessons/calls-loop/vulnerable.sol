// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transfer(address to, uint256 amount) external returns (bool);
}

contract Payouts {
    IERC20 public immutable token;
    address public immutable owner = msg.sender;
    address[] public recipients;

    constructor(IERC20 token_) {
        token = token_;
    }

    function join() external {
        recipients.push(msg.sender);
    }

    function payAll(uint256 amount) external {
        require(msg.sender == owner, "owner only");
        for (uint256 i = 0; i < recipients.length; i++) {
            require(token.transfer(recipients[i], amount), "transfer failed");
        }
    }
}
