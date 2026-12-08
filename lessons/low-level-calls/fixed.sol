// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transfer(address to, uint256 amount) external returns (bool);
}

contract Payer {
    IERC20 public immutable token;

    constructor(IERC20 token_) {
        token = token_;
    }

    function pay(address to, uint256 amount) external {
        require(token.transfer(to, amount), "transfer failed");
    }
}
