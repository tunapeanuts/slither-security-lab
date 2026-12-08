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
            function feeOf(a) -> f {
                if lt(a, 1000) {
                    leave
                }
                f := div(a, 100)
            }
            fee := feeOf(amount)
        }
    }
}
