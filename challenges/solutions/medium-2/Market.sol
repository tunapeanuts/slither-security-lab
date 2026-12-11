// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
    function transfer(address to, uint256 amount) external returns (bool);
}

/// A private market. A seller lists an item for a price in tokens and
/// chooses who may buy it. The market keeps a 1% fee, which the owner
/// withdraws before closing the market.
contract Market {
    // mapping-deletion: delete left the allow list behind, so buyers allowed
    // for an old listing could buy the item when it was listed again. Each
    // listing now has its own version of the allow list.
    struct Listing {
        address seller;
        uint256 price;
        bool sold;
        uint256 version;
        mapping(uint256 => mapping(address => bool)) allowed;
    }

    IERC20 public token;
    address public owner;
    bool public closed;
    uint256 public fees;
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
        listing.sold = false;
    }

    function allow(uint256 item, address buyer) external {
        Listing storage listing = listings[item];
        require(listing.seller == msg.sender, "seller only");
        listing.allowed[listing.version][buyer] = true;
    }

    function cancel(uint256 item) external {
        Listing storage listing = listings[item];
        require(listing.seller == msg.sender, "seller only");
        listing.seller = address(0);
        listing.price = 0;
        listing.version += 1;
    }

    // reentrancy-no-eth: a token that calls back could buy the same listing
    // twice before sold was set. Mark it sold before paying.
    function buy(uint256 item) external {
        Listing storage listing = listings[item];
        require(!listing.sold && listing.allowed[listing.version][msg.sender], "not for you");
        listing.sold = true;
        uint256 fee = listing.price / 100;
        fees += fee;
        require(token.transferFrom(msg.sender, listing.seller, listing.price - fee), "payment failed");
        require(token.transferFrom(msg.sender, address(this), fee), "fee failed");
    }

    function withdrawFees() external {
        require(msg.sender == owner, "owner only");
        uint256 amount = fees;
        fees = 0;
        require(token.transfer(owner, amount), "transfer failed");
    }

    // incorrect-equality: anyone could send the market one token and keep it
    // open for ever. Count the fees the market owes instead of its balance.
    function close() external {
        require(msg.sender == owner, "owner only");
        require(fees == 0, "withdraw the fees first");
        closed = true;
    }
}
