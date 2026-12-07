// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract DelegateGateway {
    function execute(address target, bytes calldata data) external returns (bytes memory) {
        (bool ok, bytes memory output) = target.delegatecall(data);
        require(ok, "delegatecall failed");
        return output;
    }
}
