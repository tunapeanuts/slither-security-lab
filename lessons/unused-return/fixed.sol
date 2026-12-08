// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IPool {
    function swap(uint256 amountIn) external returns (uint256 amountOut);
}

contract Seller {
    IPool public immutable pool;

    event Sold(address indexed seller, uint256 amountIn, uint256 amountOut);

    constructor(IPool pool_) {
        pool = pool_;
    }

    function sell(uint256 amountIn, uint256 minOut) external {
        uint256 amountOut = pool.swap(amountIn);
        require(amountOut >= minOut, "price moved");
        emit Sold(msg.sender, amountIn, amountOut);
    }
}
