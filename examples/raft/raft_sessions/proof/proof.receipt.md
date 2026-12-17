# Proof record of `raft/raft_sessions`

Written by `scripts/proof-gate.py` after every proof below passed. `make check-receipts` compares it with the checkout.

## Proved

`tlapm` proved every obligation of each module, from an empty cache. `tla-rs` evaluated each assumption in `assumptions.txt` to true, in `RaftSessionsAssumptions`.

| Module | Obligations |
|---|---:|
| `RaftSessionsConstants` | 0 |
| `RaftSessionsProof` | 463 |
| Total | 463 |

## Sources

- Proof `RaftSessionsAssumptions.cfg`: `191a55832b7b9f69c176c33a1ff7bdb275b1b530cdd6f474e44551afa3e265b1`
- Proof `RaftSessionsAssumptions.tla`: `71228b27da6d7cbeeb33c8a9435c9318b4f8e60ffd87409a5ff4289daa473183`
- Proof `RaftSessionsConstants.tla`: `128fa748b786b17f67e9cec4ccc9e9ed034f63ec0f1036f4a404a94471ba527c`
- Proof `RaftSessionsProof.tla`: `73e9d2fda09c30fdc1d418eb35b6e4127750e68c7dc894dc695f0ec99afa99ac`
- Proof `assumptions.txt`: `9af88eb039f29c4e8dcbf9152aba7613a0c70a0c0e91ebc620e4d9fa85f6040c`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Module `RaftSessions.tla`: `f419b1272a37031cd7376bc673198997af9b9c5ad720f844460af39889199c91`
- Module `RaftSessionsCluster.tla`: `21150f1abcbb6a77b8f7b90e166701d1ba27c6c2e953ef667d52b00f9a8c5659`
- Version `tlapm`: `bfa23dc41e1bd4a2a3f1018c0594bf8754fb331e`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/proofs.txt`: `0b28612bb4309a4cc6375c8fa5dd25a365928faafc43285529418f957e346b1b`

The `tla-rs` version is the one the repository pins, not a reading of the binary that ran. The gate refuses a `tlapm` that reports another version than the one above.
Content: 7c0ad68b70e1eab48917d5891c541777a82e360033744915f432d2258dc7eade
