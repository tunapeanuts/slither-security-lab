// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transfer(address to, uint256 amount) external returns (bool);
}

contract Payouts {
    IERC20 public immutable token;
    address public immutable owner = msg.sender;
    address[] public recipients;
    mapping(address => uint256) public owed;

    constructor(IERC20 token_) {
        token = token_;
    }

    function join() external {
        recipients.push(msg.sender);
    }

    function payAll(uint256 amount) external {
        require(msg.sender == owner, "owner only");
        for (uint256 i = 0; i < recipients.length; i++) {
            owed[recipients[i]] += amount;
        }
    }

    function claim() external {
        uint256 amount = owed[msg.sender];
        owed[msg.sender] = 0;
        require(token.transfer(msg.sender, amount), "transfer failed");
    }
}
