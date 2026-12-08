// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Initializable {
    bool private _initialized;

    modifier initializer() {
        require(!_initialized, "already initialized");
        _initialized = true;
        _;
    }

    function _disableInitializers() internal {
        _initialized = true;
    }
}

contract Wallet is Initializable {
    address public owner;

    constructor() {
        _disableInitializers();
    }

    function initialize(address owner_) external initializer {
        owner = owner_;
    }

    function execute(address target, bytes calldata data) external {
        require(msg.sender == owner, "owner only");
        (bool ok, ) = target.delegatecall(data);
        require(ok, "call failed");
    }
}
