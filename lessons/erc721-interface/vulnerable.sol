// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Art {
    mapping(uint256 => address) public ownerOf;
    mapping(address => uint256) public balanceOf;
    mapping(uint256 => address) public getApproved;
    mapping(address => mapping(address => bool)) public isApprovedForAll;

    event Transfer(
        address indexed from,
        address indexed to,
        uint256 indexed id
    );
    event Approval(
        address indexed owner,
        address indexed approved,
        uint256 indexed id
    );
    event ApprovalForAll(
        address indexed owner,
        address indexed operator,
        bool approved
    );

    constructor() {
        ownerOf[1] = msg.sender;
        balanceOf[msg.sender] = 1;
    }

    function supportsInterface(bytes4 id) external pure returns (bool) {
        return id == 0x80ac58cd || id == 0x01ffc9a7;
    }

    function setApprovalForAll(address operator, bool approved) external {
        isApprovedForAll[msg.sender][operator] = approved;
        emit ApprovalForAll(msg.sender, operator, approved);
    }

    function approve(address to, uint256 id) external returns (bool) {
        require(msg.sender == ownerOf[id], "owner only");
        getApproved[id] = to;
        emit Approval(msg.sender, to, id);
        return true;
    }

    function transferFrom(address from, address to, uint256 id)
        external
        returns (bool)
    {
        _move(from, to, id);
        return true;
    }

    function _move(address from, address to, uint256 id) internal {
        address owner = ownerOf[id];
        require(owner == from, "wrong owner");
        require(
            msg.sender == owner ||
                msg.sender == getApproved[id] ||
                isApprovedForAll[owner][msg.sender],
            "not allowed"
        );
        delete getApproved[id];
        balanceOf[from] -= 1;
        balanceOf[to] += 1;
        ownerOf[id] = to;
        emit Transfer(from, to, id);
    }
}
