// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function balanceOf(address account) external view returns (uint256);
    function transferFrom(address from, address to, uint256 amount)
        external
        returns (bool);
}

interface IPayer {
    function pay(uint256 amount) external;
}

contract Shop {
    uint256 public constant PRICE = 100;
    IERC20 public immutable token;
    mapping(address => uint256) public items;

    constructor(IERC20 token_) {
        token = token_;
    }

    function buy() external {
        uint256 before = token.balanceOf(address(this));
        IPayer(msg.sender).pay(PRICE);
        require(token.balanceOf(address(this)) - before >= PRICE, "not paid");
        items[msg.sender] += 1;
    }
}
