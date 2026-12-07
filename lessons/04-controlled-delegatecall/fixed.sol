// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract DelegateGateway {
    address public immutable trustedTarget;

    constructor(address target) {
        trustedTarget = target;
    }

    function execute(bytes calldata data) external returns (bytes memory) {
        (bool ok, bytes memory output) = trustedTarget.call(data);
        require(ok, "call failed");
        return output;
    }
}
