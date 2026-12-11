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
    // The one module the vault trusts, fixed when it is deployed.
    address public immutable module;
    mapping(address => uint256) public balances;

    // missing-zero-check: a keeper of address(0) would lock every keeper
    // function for good. Reject it here and in setKeeper.
    constructor(IERC20 _token, address _keeper, address _module) {
        require(_keeper != address(0) && _module != address(0), "zero address");
        token = _token;
        keeper = _keeper;
        module = _module;
    }

    function setKeeper(address newKeeper) external {
        require(msg.sender == keeper, "keeper only");
        require(newKeeper != address(0), "zero address");
        keeper = newKeeper;
    }

    // arbitrary-send-erc20: anyone could move the tokens of anyone who had
    // approved the vault. Take the tokens from the caller, who may still
    // credit them to someone else.
    // tautology: amount >= 0 is always true for a uint. Check amount > 0.
    // reentrancy-benign: credit the balance before the external call.
    function depositFor(address owner, uint256 amount) external {
        require(amount > 0, "nothing to deposit");
        balances[owner] += amount;
        require(token.transferFrom(msg.sender, address(this), amount), "transfer failed");
    }

    function withdraw(uint256 amount) external {
        balances[msg.sender] -= amount;
        require(token.transfer(msg.sender, amount), "transfer failed");
    }

    // unused-return: approve can return false instead of reverting.
    function lend(address strategy, uint256 amount) external {
        require(msg.sender == keeper, "keeper only");
        require(token.approve(strategy, amount), "approve failed");
    }

    // controlled-delegatecall: anyone could run any code with the vault's
    // storage and tokens. As in the lesson, only the keeper may now ask one
    // trusted module, with a plain call: the module's code runs on its own
    // storage, not the vault's. Slither still reports a delegatecall to an
    // address set from the constructor's arguments.
    function runModule(bytes calldata data) external {
        require(msg.sender == keeper, "keeper only");
        (bool ok, ) = module.call(data);
        require(ok, "module failed");
    }
}
