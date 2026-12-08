// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.5.17;

contract Queue {
    address public owner = msg.sender;
    mapping(uint256 => uint256) public items;
    uint256 public count;

    function add(uint256 value) public {
        items[count] = value;
        count += 1;
    }

    function set(uint256 index, uint256 value) public {
        require(index < count, "out of range");
        items[index] = value;
    }
}
