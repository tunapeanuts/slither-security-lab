// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract PaymentForwarder {
    function forward(address payable recipient) external payable {
        recipient.call{value: msg.value}("");
    }
}
