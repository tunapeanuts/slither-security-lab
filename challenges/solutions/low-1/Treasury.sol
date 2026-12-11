// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

/// Holds the protocol's fees. The admin sets the fee rate and the collector
/// that receives the funds, and can hand the admin role to someone else.
contract Treasury {
    address public admin;
    address public collector;
    uint256 public feeBps = 30;

    // events-access, events-maths: changes to who is in charge and to the
    // fee were silent. Events let users and monitors see them.
    event AdminChanged(address indexed previous, address indexed next);
    event CollectorChanged(address indexed previous, address indexed next);
    event FeeChanged(uint256 previous, uint256 next);

    modifier onlyAdmin() {
        require(msg.sender == admin, "admin only");
        _;
    }

    // missing-zero-check: a forgotten argument became address(0), and the
    // funds or the admin role went to no one. Reject it.
    constructor(address _collector) {
        require(_collector != address(0), "zero address");
        admin = msg.sender;
        collector = _collector;
    }

    receive() external payable {}

    function setAdmin(address newAdmin) external onlyAdmin {
        require(newAdmin != address(0), "zero address");
        emit AdminChanged(admin, newAdmin);
        admin = newAdmin;
    }

    function setCollector(address newCollector) external onlyAdmin {
        require(newCollector != address(0), "zero address");
        emit CollectorChanged(collector, newCollector);
        collector = newCollector;
    }

    function setFee(uint256 newFeeBps) external onlyAdmin {
        require(newFeeBps <= 1000, "fee too high");
        emit FeeChanged(feeBps, newFeeBps);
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
