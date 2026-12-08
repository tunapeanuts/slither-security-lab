// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Vault {
    mapping(address => uint256) public balanceOf;
    uint256 public fees;

    function deposit() external payable {
        uint256 fee = _fee(msg.value);
        fees += fee;
        balanceOf[msg.sender] += msg.value - fee;
    }

    function _fee(uint256 amount) internal pure returns (uint256 fee) {
        assembly {
            if lt(amount, 1000) {
                mstore(0, 0)
                return(0, 32)
            }
            fee := div(amount, 100)
        }
    }
}
