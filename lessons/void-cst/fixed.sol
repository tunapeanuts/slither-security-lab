// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Pausable {
    bool public paused = true;

    function _unpause() internal {
        paused = false;
    }
}

contract Shop is Pausable {
    constructor() {
        _unpause();
    }

    function buy() external payable {
        require(!paused, "paused");
    }
}
