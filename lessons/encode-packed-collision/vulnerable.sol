// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Names {
    mapping(bytes32 => address) public ownerOf;

    function register(string calldata first, string calldata last) external {
        bytes32 id = keccak256(abi.encodePacked(first, last));
        require(ownerOf[id] == address(0), "taken");
        ownerOf[id] = msg.sender;
    }
}
