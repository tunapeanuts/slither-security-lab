// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

// A simplified stand-in for Gelato's GelatoVRFConsumerBase.
abstract contract GelatoVRFConsumerBase {
    event RequestedRandomness(uint256 round, bytes data);

    uint256 private nextRequest;

    function _requestRandomness(bytes memory extraData)
        internal
        returns (uint256 requestId)
    {
        requestId = nextRequest++;
        emit RequestedRandomness(requestId, extraData);
    }

    function _fulfillRandomness(
        uint256 randomness,
        uint256 requestId,
        bytes memory extraData
    ) internal virtual;
}

contract Lottery is GelatoVRFConsumerBase {
    address public immutable owner = msg.sender;

    address[] public players;
    address public winner;

    function enter() external payable {
        require(msg.value == 0.1 ether, "ticket is 0.1 ether");
        players.push(msg.sender);
    }

    function draw() external {
        require(msg.sender == owner, "owner only");
        _requestRandomness("");
    }

    function _fulfillRandomness(uint256 randomness, uint256, bytes memory)
        internal
        override
    {
        winner = players[randomness % players.length];
    }
}
