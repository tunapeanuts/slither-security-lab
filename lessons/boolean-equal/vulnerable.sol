// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Shop {
    address public immutable owner = msg.sender;
    bool public paused;

    function setPaused(bool paused_) external {
        require(msg.sender == owner, "owner only");
        paused = paused_;
    }

    function buy() external payable {
        require(paused == false, "paused");
    }
}
