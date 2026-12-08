// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IL1Block {
    function number() external view returns (uint64);
}

contract Snapshot {
    IL1Block constant L1_BLOCK =
        IL1Block(0x4200000000000000000000000000000000000015);

    uint256 public snapshotBlock;

    function take() external {
        snapshotBlock = L1_BLOCK.number();
    }
}
