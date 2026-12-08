// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Club {
    uint256 public constant FEE = 0.01 ether;
    mapping(address => bool) public member;

    function join() external payable {
        _chargeFee();
        member[msg.sender] = true;
    }

    function _chargeFee() internal view {
        require(msg.value == FEE, "fee required");
    }
}
