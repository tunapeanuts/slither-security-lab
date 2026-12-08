// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IPyth {
    struct Price {
        int64 price;
        uint64 conf;
        int32 expo;
        uint256 publishTime;
    }

    function getPrice(bytes32 id) external view returns (Price memory);
    function getPriceUnsafe(bytes32 id) external view returns (Price memory);
    function getPriceNoOlderThan(bytes32 id, uint256 age)
        external
        view
        returns (Price memory);
}

contract Loans {
    IPyth public immutable pyth;
    bytes32 public immutable priceId;

    constructor(IPyth pyth_, bytes32 priceId_) {
        pyth = pyth_;
        priceId = priceId_;
    }

    function maxBorrow(uint256 collateral) public view returns (uint256) {
        IPyth.Price memory p = pyth.getPriceNoOlderThan(priceId, 60);
        require(p.conf * 50 <= uint64(p.price), "price too uncertain");
        require(p.price > 0, "bad price");
        return collateral * uint256(uint64(p.price)) / 2;
    }
}
