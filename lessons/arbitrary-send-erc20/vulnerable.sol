// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transferFrom(address from, address to, uint256 amount)
        external
        returns (bool);
}

contract Pool {
    IERC20 public immutable token;
    mapping(address => uint256) public balanceOf;

    constructor(IERC20 token_) {
        token = token_;
    }

    function deposit(address from, uint256 amount) external {
        bool ok = token.transferFrom(from, address(this), amount);
        require(ok, "transfer failed");
        balanceOf[msg.sender] += amount;
    }
}
