// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

/// Players buy tickets for themselves or their friends. The owner draws a
/// winner, who takes the whole pot, and then closes the raffle.
contract Raffle {
    address public owner;
    // Delivers verifiable randomness, as an oracle such as Chainlink VRF does.
    address public immutable coordinator;
    uint256 public price;
    address[] public players;
    address public winner;

    constructor(uint256 _price, address _coordinator) {
        owner = msg.sender;
        price = _price;
        coordinator = _coordinator;
    }

    // msg-value-loop: msg.value is the same in every round, so one payment
    // passed the check for every ticket. Check the total once, outside.
    function buyTickets(address[] calldata holders) external payable {
        require(msg.value == price * holders.length, "pay for every ticket");
        for (uint256 i = 0; i < holders.length; i++) {
            players.push(holders[i]);
        }
    }

    // weak-prng: block.timestamp is known to everyone, and the block
    // producer can nudge it. Take the number from the coordinator instead.
    function draw(uint256 randomness) external {
        require(msg.sender == coordinator, "coordinator only");
        require(winner == address(0), "already drawn");
        winner = players[randomness % players.length];
        payable(winner).transfer(address(this).balance);
    }

    // suicidal: anyone could destroy the raffle, tickets and pot included.
    function close() external {
        require(msg.sender == owner, "owner only");
        selfdestruct(payable(owner));
    }
}
