// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transfer(address to, uint256 amount) external returns (bool);
}

/// Users register for an airdrop. The owner then sends the same amount of
/// tokens to everyone who registered.
contract Airdrop {
    IERC20 public token;
    address public owner;
    address[] public recipients;
    mapping(address => bool) public registered;

    event Sent(address indexed to, uint256 amount);

    modifier onlyOwner() {
        if (msg.sender == owner) {
            _;
        }
    }

    constructor(IERC20 _token) {
        token = _token;
        owner = msg.sender;
    }

    function register() external {
        require(!registered[msg.sender], "already registered");
        registered[msg.sender] = true;
        recipients.push(msg.sender);
    }

    function airdrop(uint256 amount) external onlyOwner {
        for (uint256 i = 0; i < recipients.length; i++) {
            require(token.transfer(recipients[i], amount), "transfer failed");
            emit Sent(recipients[i], amount);
        }
    }
}
