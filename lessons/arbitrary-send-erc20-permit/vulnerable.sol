// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20Permit {
    function permit(
        address owner,
        address spender,
        uint256 value,
        uint256 deadline,
        uint8 v,
        bytes32 r,
        bytes32 s
    ) external;
    function transferFrom(address from, address to, uint256 amount)
        external
        returns (bool);
}

contract Pool {
    IERC20Permit public immutable token;
    mapping(address => uint256) public balanceOf;

    constructor(IERC20Permit token_) {
        token = token_;
    }

    function depositWithPermit(
        address from,
        uint256 amount,
        uint256 deadline,
        uint8 v,
        bytes32 r,
        bytes32 s
    ) external {
        token.permit(from, address(this), amount, deadline, v, r, s);
        bool ok = token.transferFrom(from, address(this), amount);
        require(ok, "transfer failed");
        balanceOf[msg.sender] += amount;
    }
}
