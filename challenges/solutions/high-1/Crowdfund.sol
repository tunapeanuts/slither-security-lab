// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IERC20 {
    function transferFrom(address from, address to, uint256 amount) external returns (bool);
}

/// Backers pledge Ether until the deadline. If the goal is met, the creator
/// claims it; if not, backers take their pledges back. The creator also pays
/// backers a reward in tokens.
contract Crowdfund {
    IERC20 public reward;
    address public creator;
    uint256 public goal;
    uint256 public deadline;
    uint256 public raised;
    mapping(address => uint256) public pledged;

    constructor(IERC20 _reward, uint256 _goal, uint256 duration) {
        reward = _reward;
        creator = msg.sender;
        goal = _goal;
        deadline = block.timestamp + duration;
    }

    function pledge() external payable {
        require(block.timestamp < deadline, "ended");
        pledged[msg.sender] += msg.value;
        raised += msg.value;
    }

    // arbitrary-send-eth came from tx.origin: Slither does not count it as
    // access control. Checking msg.sender fixes tx-origin too.
    function claim() external {
        require(msg.sender == creator, "not the creator");
        require(block.timestamp >= deadline && raised >= goal, "not yet");
        payable(creator).transfer(address(this).balance);
    }

    // reentrancy-eth: zero the pledge before sending, so a backer who
    // re-enters refund gets nothing more.
    function refund() external {
        require(block.timestamp >= deadline && raised < goal, "no refunds");
        uint256 amount = pledged[msg.sender];
        pledged[msg.sender] = 0;
        (bool ok, ) = msg.sender.call{value: amount}("");
        require(ok, "send failed");
    }

    // unchecked-transfer: a token can return false instead of reverting, so
    // check the result. Only the creator may spend the creator's tokens.
    function sendReward(address backer, uint256 amount) external {
        require(msg.sender == creator, "not the creator");
        require(reward.transferFrom(msg.sender, backer, amount), "transfer failed");
    }
}
