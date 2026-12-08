// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Scores {
    uint256[3] public scores;

    function record(uint256 slot, uint256 score) external {
        scores[slot] = score;
    }

    function reset() external {
        clear(scores);
    }

    function clear(uint256[3] memory list) internal pure {
        for (uint256 i = 0; i < list.length; i++) {
            list[i] = 0;
        }
    }
}
