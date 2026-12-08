// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.4.26;

contract Fees {
    uint256 public feeBps;

    constructor(uint256 feeBps_) public {
        feeBps = feeBps_;
    }
}

contract Store is Fees {
    constructor(uint256 feeBps_) Fees(feeBps_) public {}

    function price(uint256 amount) public view returns (uint256) {
        return amount + amount * feeBps / 10000;
    }
}

contract DiscountStore is Store {
    constructor() Store(50) public {}
}
