// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Wallets {
    struct Wallet {
        uint256 balance;
        mapping(address => bool) canSpend;
    }

    mapping(address => Wallet) private wallets;

    function deposit() external payable {
        wallets[msg.sender].balance += msg.value;
    }

    function allow(address spender) external {
        wallets[msg.sender].canSpend[spender] = true;
    }

    function spend(address owner, uint256 amount) external {
        Wallet storage w = wallets[owner];
        require(msg.sender == owner || w.canSpend[msg.sender], "not allowed");
        w.balance -= amount;
        payable(msg.sender).transfer(amount);
    }

    function close() external {
        uint256 amount = wallets[msg.sender].balance;
        delete wallets[msg.sender];
        payable(msg.sender).transfer(amount);
    }
}
