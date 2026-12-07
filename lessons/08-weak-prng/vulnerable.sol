// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Lottery {
    address[] public players;
    address public winner;

    function enter() external payable {
        require(msg.value == 0.1 ether, "send 0.1 ether");
        players.push(msg.sender);
    }

    function draw() external {
        uint256 index = block.timestamp % players.length;
        winner = players[index];
    }
}
