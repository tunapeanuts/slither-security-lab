// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Shipping {
    function cost(uint8 zone, uint256 weight, bool express)
        public
        pure
        returns (uint256 price)
    {
        if (zone == 1) {
            price = 5;
        } else if (zone == 2) {
            price = 7;
        } else if (zone == 3) {
            price = 9;
        } else if (zone == 4) {
            price = 12;
        } else if (zone == 5) {
            price = 15;
        } else if (zone == 6) {
            price = 20;
        } else {
            revert("unknown zone");
        }
        if (weight > 50) {
            price += 35;
        } else if (weight > 30) {
            price += 20;
        } else if (weight > 10) {
            price += 8;
        } else if (weight > 2) {
            price += 3;
        }
        if (express) {
            if (zone > 3) {
                price *= 3;
            } else {
                price *= 2;
            }
        }
    }
}
