// SPDX-License-Identifier: AGPL-3.0-only
pragma solidity 0.4.26;

contract Registry {
    bool public unlocked = false;
    mapping(bytes32 => address) public resolve;

    struct Record {
        bytes32 name;
        address addr;
    }

    function register(bytes32 name, address addr) public {
        Record memory record;
        record.name = name;
        record.addr = addr;
        resolve[name] = addr;
        require(unlocked);
    }
}
