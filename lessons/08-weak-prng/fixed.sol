// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Lottery {
    // Delivers verifiable randomness, as an oracle such as Chainlink VRF does.
    address public immutable coordinator;
    address[] public players;
    address public winner;

    constructor(address coordinator_) {
        coordinator = coordinator_;
    }

    function enter() external payable {
        require(msg.value == 0.1 ether, "send 0.1 ether");
        players.push(msg.sender);
    }

    function fulfillRandomness(uint256 randomness) external {
        require(msg.sender == coordinator, "coordinator only");
        winner = players[randomness % players.length];
    }
}
