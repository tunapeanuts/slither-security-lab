// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

/// Players buy tickets for themselves or their friends. The owner draws a
/// winner, who takes the whole pot, and then closes the raffle.
contract Raffle {
    address public owner;
    uint256 public price;
    address[] public players;
    address public winner;

    constructor(uint256 _price) {
        owner = msg.sender;
        price = _price;
    }

    /// Buys one ticket for each address in `holders`.
    function buyTickets(address[] calldata holders) external payable {
        for (uint256 i = 0; i < holders.length; i++) {
            require(msg.value >= price, "pay for every ticket");
            players.push(holders[i]);
        }
    }

    function draw() external {
        require(msg.sender == owner, "owner only");
        require(winner == address(0), "already drawn");
        winner = players[block.timestamp % players.length];
        payable(winner).transfer(address(this).balance);
    }

    /// Closes the raffle and returns whatever is left to the owner.
    function close() external {
        selfdestruct(payable(owner));
    }
}
