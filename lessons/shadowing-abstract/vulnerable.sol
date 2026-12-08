// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.5.17;

contract VaultStorage {
    address internal admin;
    bool public paused;
}

contract Pausable is VaultStorage {
    function pause() public {
        require(msg.sender == admin, "admin only");
        paused = true;
    }
}

contract Vault is Pausable {
    address internal admin;

    constructor() public {
        admin = msg.sender;
    }

    function withdraw(uint256 amount) public {
        require(!paused, "paused");
        require(msg.sender == admin, "admin only");
        msg.sender.transfer(amount);
    }

    function() external payable {}
}
