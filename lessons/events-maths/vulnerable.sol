// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Market {
    address public immutable owner = msg.sender;
    uint256 public feeBps = 30;

    function setFee(uint256 newFeeBps) external {
        require(msg.sender == owner, "owner only");
        require(newFeeBps <= 1_000, "fee too high");
        feeBps = newFeeBps;
    }

    function fee(uint256 amount) external view returns (uint256) {
        return amount * feeBps / 10_000;
    }
}
