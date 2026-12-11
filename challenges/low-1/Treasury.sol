// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

/// Holds the protocol's fees. The admin sets the fee rate and the collector
/// that receives the funds, and can hand the admin role to someone else.
contract Treasury {
    address public admin;
    address public collector;
    uint256 public feeBps = 30;

    modifier onlyAdmin() {
        require(msg.sender == admin, "admin only");
        _;
    }

    constructor(address _collector) {
        admin = msg.sender;
        collector = _collector;
    }

    receive() external payable {}

    function setAdmin(address newAdmin) external onlyAdmin {
        admin = newAdmin;
    }

    function setCollector(address newCollector) external onlyAdmin {
        collector = newCollector;
    }

    function setFee(uint256 newFeeBps) external onlyAdmin {
        require(newFeeBps <= 1000, "fee too high");
        feeBps = newFeeBps;
    }

    /// The fee on `amount`, in basis points.
    function feeOn(uint256 amount) external view returns (uint256) {
        return amount * feeBps / 10_000;
    }

    function sweep() external {
        require(msg.sender == collector, "collector only");
        payable(collector).transfer(address(this).balance);
    }
}
