// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

interface IInbox {
    function createRetryableTicket(
        address to,
        uint256 l2CallValue,
        uint256 maxSubmissionCost,
        address excessFeeRefundAddress,
        address callValueRefundAddress,
        uint256 gasLimit,
        uint256 maxFeePerGas,
        bytes calldata data
    ) external payable returns (uint256);
}

interface IL2Staking {
    function claimRewards(address user) external;
    function unstake(address user) external;
    function claimAndUnstake(address user) external;
}

contract StakingGateway {
    IInbox public immutable inbox;
    address public immutable l2Staking;

    constructor(IInbox inbox_, address l2Staking_) {
        inbox = inbox_;
        l2Staking = l2Staking_;
    }

    function exit(
        uint256 maxSubmissionCost,
        uint256 gasLimit,
        uint256 maxFeePerGas
    ) external payable {
        inbox.createRetryableTicket{value: msg.value / 2}(
            l2Staking,
            0,
            maxSubmissionCost,
            msg.sender,
            msg.sender,
            gasLimit,
            maxFeePerGas,
            abi.encodeCall(IL2Staking.claimRewards, (msg.sender))
        );
        inbox.createRetryableTicket{value: msg.value / 2}(
            l2Staking,
            0,
            maxSubmissionCost,
            msg.sender,
            msg.sender,
            gasLimit,
            maxFeePerGas,
            abi.encodeCall(IL2Staking.unstake, (msg.sender))
        );
    }
}
