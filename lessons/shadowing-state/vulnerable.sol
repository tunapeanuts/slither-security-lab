// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.5.17;

contract Owned {
    address public owner;

    constructor() public {
        owner = msg.sender;
    }

    modifier onlyOwner() {
        require(msg.sender == owner, "owner only");
        _;
    }
}

contract Safe is Owned {
    address public owner;

    function transferOwnership(address newOwner) public onlyOwner {
        owner = newOwner;
    }

    function withdraw() public onlyOwner {
        msg.sender.transfer(address(this).balance);
    }

    function() external payable {}
}
