// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function transfer(address to, uint256 amount) external returns (bool);
    function approve(address spender, uint256 amount) external returns (bool);
}

/// A token vault. Users deposit tokens, and the keeper puts them to work:
/// it lends them to a strategy and runs maintenance modules.
contract Vault {
    IERC20 public token;
    address public keeper;
    mapping(address => uint256) public balances;

    constructor(IERC20 _token, address _keeper) {
        token = _token;
        keeper = _keeper;
    }

    function setKeeper(address newKeeper) external {
        require(msg.sender == keeper, "keeper only");
        keeper = newKeeper;
    }

    /// Deposits `amount` for `owner`, who has approved the vault.
    function depositFor(address owner, uint256 amount) external {
        require(amount >= 0, "nothing to deposit");
        require(token.transferFrom(owner, address(this), amount), "transfer failed");
        balances[owner] += amount;
    }

    function withdraw(uint256 amount) external {
        balances[msg.sender] -= amount;
        require(token.transfer(msg.sender, amount), "transfer failed");
    }

    /// Lets `strategy` pull up to `amount` of the vault's tokens.
    function lend(address strategy, uint256 amount) external {
        require(msg.sender == keeper, "keeper only");
        token.approve(strategy, amount);
    }

    /// Runs a maintenance module's code on the vault's storage.
    function runModule(address module, bytes calldata data) external {
        (bool ok, ) = module.delegatecall(data);
        require(ok, "module failed");
    }
}
