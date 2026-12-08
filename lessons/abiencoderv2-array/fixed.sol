// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.5.17;
pragma experimental ABIEncoderV2;

contract Board {
    uint256[2][3] public grid = [[1, 2], [3, 4], [5, 6]];

    function snapshot() public view returns (bytes memory) {
        return abi.encode(grid);
    }
}
