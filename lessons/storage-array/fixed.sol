// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.5.17;

contract Ledger {
    int256[3] public deltas;

    function reset() public {
        deltas = [-1, -1, -1];
    }
}
