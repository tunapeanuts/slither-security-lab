// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.5.17;

contract Queue {
    address public owner = msg.sender;
    uint256[] public items;

    function resize(uint256 length) public {
        items.length = length;
    }

    function set(uint256 index, uint256 value) public {
        items[index] = value;
    }
}
