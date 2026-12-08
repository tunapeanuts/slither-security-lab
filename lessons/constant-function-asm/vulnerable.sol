// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.4.26;

contract PriceFeed {
    uint256 public price = 100;
    uint256 public reads;

    function latestPrice() public view returns (uint256 p) {
        assembly {
            sstore(reads_slot, add(sload(reads_slot), 1))
            p := sload(price_slot)
        }
    }
}
