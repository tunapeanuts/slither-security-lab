// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Range {
    function width(uint256 a, uint256 b) external pure returns (uint256) {
        (uint256 lo, uint256 hi) = _order(a, b);
        return hi - lo;
    }

    function _order(uint256 a, uint256 b)
        internal
        pure
        returns (uint256 lo, uint256 hi)
    {
        assembly {
            lo := a
            hi := b
            if gt(a, b) {
                lo := b
                hi := a
            }
            mstore(0, lo)
            mstore(32, hi)
            return(0, 64)
        }
    }
}
