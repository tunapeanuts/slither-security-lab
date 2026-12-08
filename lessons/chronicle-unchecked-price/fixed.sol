// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IChronicle {
    function read() external view returns (uint256 value);
    function tryReadWithAge()
        external
        view
        returns (bool ok, uint256 value, uint256 age);
}

contract Loans {
    IChronicle public immutable oracle;

    constructor(IChronicle oracle_) {
        oracle = oracle_;
    }

    function maxBorrow(uint256 collateral) public view returns (uint256) {
        (bool ok, uint256 price, uint256 age) = oracle.tryReadWithAge();
        require(ok, "no price");
        require(block.timestamp - age <= 1 hours, "price too old");
        return _limit(collateral, price);
    }

    function _limit(uint256 collateral, uint256 price)
        internal
        pure
        returns (uint256)
    {
        return collateral * price / 1e18 / 2;
    }
}
