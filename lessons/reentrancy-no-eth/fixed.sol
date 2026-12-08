// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transfer(address to, uint256 amount) external returns (bool);
    function transferFrom(address from, address to, uint256 amount)
        external
        returns (bool);
}

contract TokenVault {
    IERC20 public immutable token;
    mapping(address => uint256) public balanceOf;

    constructor(IERC20 token_) {
        token = token_;
    }

    function deposit(uint256 amount) external {
        balanceOf[msg.sender] += amount;
        require(
            token.transferFrom(msg.sender, address(this), amount),
            "transfer failed"
        );
    }

    function withdraw() external {
        uint256 amount = balanceOf[msg.sender];
        balanceOf[msg.sender] = 0;
        require(token.transfer(msg.sender, amount), "transfer failed");
    }
}
