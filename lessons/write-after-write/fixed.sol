// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Market {
    address public immutable owner = msg.sender;
    uint256 public buyFee;
    uint256 public sellFee;

    function setFees(uint256 buyFee_, uint256 sellFee_) external {
        require(msg.sender == owner, "owner only");
        buyFee = buyFee_;
        sellFee = sellFee_;
    }
}
