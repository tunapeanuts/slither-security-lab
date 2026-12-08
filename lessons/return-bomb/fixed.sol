// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.8.20;

contract Relayer {
    mapping(bytes32 => bool) public done;

    event Relayed(bytes32 indexed id, bool success);

    function relay(address target, bytes calldata data) external {
        bytes32 id = keccak256(abi.encode(target, data));
        require(!done[id], "already relayed");
        done[id] = true;
        bytes memory payload = data;
        bool success;
        assembly {
            success := call(
                100000,
                target,
                0,
                add(payload, 0x20),
                mload(payload),
                0,
                0
            )
        }
        emit Relayed(id, success);
    }
}
