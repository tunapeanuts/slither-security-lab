// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IVault {
    function deposit() external payable;
    function withdraw(uint256 amount) external;
}

abstract contract Vault is IVault {
    mapping(address => uint256) public balanceOf;

    function deposit() external payable {
        balanceOf[msg.sender] += msg.value;
    }
}
