// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Wallets {
    struct Wallet {
        uint256 balance;
        uint256 version;
        mapping(uint256 => mapping(address => bool)) canSpend;
    }

    mapping(address => Wallet) private wallets;

    function deposit() external payable {
        wallets[msg.sender].balance += msg.value;
    }

    function allow(address spender) external {
        Wallet storage w = wallets[msg.sender];
        w.canSpend[w.version][spender] = true;
    }

    function spend(address owner, uint256 amount) external {
        Wallet storage w = wallets[owner];
        require(
            msg.sender == owner || w.canSpend[w.version][msg.sender],
            "not allowed"
        );
        w.balance -= amount;
        payable(msg.sender).transfer(amount);
    }

    function close() external {
        Wallet storage w = wallets[msg.sender];
        uint256 amount = w.balance;
        w.balance = 0;
        w.version += 1;
        payable(msg.sender).transfer(amount);
    }
}
