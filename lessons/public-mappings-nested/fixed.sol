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

    mapping(uint256 => Listing) internal listings;

    function list(uint256 id, uint256 amount, uint8 decimals) public {
        listings[id] = Listing(msg.sender, Price(amount, decimals));
    }

    function listing(uint256 id)
        public
        view
        returns (address seller, uint256 amount, uint8 decimals)
    {
        Listing storage item = listings[id];
        return (item.seller, item.price.amount, item.price.decimals);
    }
}
