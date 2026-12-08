// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Payer {
    address public immutable token;

    constructor(address token_) {
        token = token_;
    }

    function pay(address to, uint256 amount) external {
        (bool ok, ) = token.call(
            abi.encodeWithSignature("transfer(address,uint256)", to, amount)
        );
        require(ok, "transfer failed");
    }
}
