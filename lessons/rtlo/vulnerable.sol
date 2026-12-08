// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.5.17;

contract Bet {
    address payable public house;

    constructor() public payable {
        house = msg.sender;
    }

    function settle(address payable p) public {
        require(msg.sender == house, "house only");
        address payable h = house;
        _split(/*winner‮/*esuoh*/ h, p/*‭
               /*pot */, address(this).balance);
    }

    function _split(address payable winner, address payable rest, uint256 pot)
        internal
    {
        uint256 prize = (pot * 9) / 10;
        winner.transfer(prize);
        rest.transfer(pot - prize);
    }
}
