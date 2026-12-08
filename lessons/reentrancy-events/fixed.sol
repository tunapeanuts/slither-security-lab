// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transfer(address to, uint256 amount) external returns (bool);
}

contract Rewards {
    IERC20 public immutable token;
    mapping(address => uint256) public rewardOf;
    uint256 public claims;

    event Claimed(address indexed user, uint256 amount);

    constructor(IERC20 token_) {
        token = token_;
    }

    function claim() external {
        uint256 amount = rewardOf[msg.sender];
        rewardOf[msg.sender] = 0;
        claims += 1;
        emit Claimed(msg.sender, amount);
        require(token.transfer(msg.sender, amount), "transfer failed");
    }
}
