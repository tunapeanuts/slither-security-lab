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
    mapping(address => uint256) public owed;

    event Sent(address indexed to, uint256 amount);

    // incorrect-modifier: for anyone but the owner, the modifier skipped the
    // function without reverting, so the call looked like it succeeded.
    modifier onlyOwner() {
        require(msg.sender == owner, "owner only");
        _;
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

    // calls-loop: one recipient whose transfer failed stopped the airdrop for
    // everyone. Record what each is owed, and let them claim it.
    function airdrop(uint256 amount) external onlyOwner {
        for (uint256 i = 0; i < recipients.length; i++) {
            owed[recipients[i]] += amount;
        }
    }

    // reentrancy-events: the event came after the external call, so a token
    // that calls back could make the events appear out of order.
    function claim() external {
        uint256 amount = owed[msg.sender];
        owed[msg.sender] = 0;
        emit Sent(msg.sender, amount);
        require(token.transfer(msg.sender, amount), "transfer failed");
    }
}
