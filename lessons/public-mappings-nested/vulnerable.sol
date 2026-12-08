// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.4.26;

contract Market {
    struct Price {
        uint256 amount;
        uint8 decimals;
    }

    struct Listing {
        address seller;
        Price price;
    }

    mapping(uint256 => Listing) public listings;

    function list(uint256 id, uint256 amount, uint8 decimals) public {
        listings[id] = Listing(msg.sender, Price(amount, decimals));
    }
}
