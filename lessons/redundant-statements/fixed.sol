// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IPool {
    function swap(uint256 amountIn) external returns (uint256);
}

contract Router {
    IPool public immutable pool;

    constructor(IPool pool_) {
        pool = pool_;
    }

    function swap(uint256 amountIn, uint256 deadline)
        external
        returns (uint256)
    {
        require(block.timestamp <= deadline, "expired");
        return pool.swap(amountIn);
    }
}
