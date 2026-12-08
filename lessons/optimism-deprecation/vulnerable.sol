// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IL1BlockNumber {
    function getL1BlockNumber() external view returns (uint256);
}

contract Snapshot {
    IL1BlockNumber constant L1_BLOCK_NUMBER =
        IL1BlockNumber(0x4200000000000000000000000000000000000013);

    uint256 public snapshotBlock;

    function take() external {
        snapshotBlock = L1_BLOCK_NUMBER.getL1BlockNumber();
    }
}
