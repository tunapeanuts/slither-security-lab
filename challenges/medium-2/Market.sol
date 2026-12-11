// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function transfer(address to, uint256 amount) external returns (bool);
    function balanceOf(address account) external view returns (uint256);
}

/// A private market. A seller lists an item for a price in tokens and
/// chooses who may buy it. The market keeps a 1% fee, which the owner
/// withdraws before closing the market.
contract Market {
    struct Listing {
        address seller;
        uint256 price;
        bool sold;
        mapping(address => bool) allowed;
    }

    IERC20 public token;
    address public owner;
    bool public closed;
    mapping(uint256 => Listing) private listings;

    constructor(IERC20 _token) {
        token = _token;
        owner = msg.sender;
    }

    function list(uint256 item, uint256 price) external {
        require(!closed, "closed");
        Listing storage listing = listings[item];
        require(listing.seller == address(0), "already listed");
        listing.seller = msg.sender;
        listing.price = price;
    }

    function allow(uint256 item, address buyer) external {
        require(listings[item].seller == msg.sender, "seller only");
        listings[item].allowed[buyer] = true;
    }

    function cancel(uint256 item) external {
        require(listings[item].seller == msg.sender, "seller only");
        delete listings[item];
    }

    function buy(uint256 item) external {
        Listing storage listing = listings[item];
        require(!listing.sold && listing.allowed[msg.sender], "not for you");
        uint256 fee = listing.price / 100;
        require(token.transferFrom(msg.sender, listing.seller, listing.price - fee), "payment failed");
        require(token.transferFrom(msg.sender, address(this), fee), "fee failed");
        listing.sold = true;
    }

    function withdrawFees() external {
        require(msg.sender == owner, "owner only");
        require(token.transfer(owner, token.balanceOf(address(this))), "transfer failed");
    }

    function close() external {
        require(msg.sender == owner, "owner only");
        require(token.balanceOf(address(this)) == 0, "withdraw the fees first");
        closed = true;
    }
}
