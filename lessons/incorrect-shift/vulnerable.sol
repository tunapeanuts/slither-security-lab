// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Packer {
    function high(uint256 packed) external pure returns (uint128 value) {
        assembly {
            value := shr(packed, 128)
        }
    }
}
