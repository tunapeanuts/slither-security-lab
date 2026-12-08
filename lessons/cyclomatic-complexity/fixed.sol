// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Shipping {
    function cost(uint8 zone, uint256 weight, bool express)
        public
        pure
        returns (uint256 price)
    {
        price = zonePrice(zone) + weightSurcharge(weight);
        if (express) {
            price *= zone > 3 ? 3 : 2;
        }
    }

    function zonePrice(uint8 zone) internal pure returns (uint256) {
        require(zone >= 1 && zone <= 6, "unknown zone");
        uint8[6] memory prices = [5, 7, 9, 12, 15, 20];
        return prices[zone - 1];
    }

    function weightSurcharge(uint256 weight) internal pure returns (uint256) {
        if (weight > 50) return 35;
        if (weight > 30) return 20;
        if (weight > 10) return 8;
        if (weight > 2) return 3;
        return 0;
    }
}
