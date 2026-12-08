// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.4.26;

contract Orders {
    enum Status { Open, Paid, Shipped }

    mapping(uint256 => Status) public statusOf;

    function setStatus(uint256 id, uint256 status) public {
        statusOf[id] = Status(status);
    }
}
