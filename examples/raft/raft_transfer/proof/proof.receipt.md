# Proof record of `raft/raft_transfer`

Written by `scripts/proof-gate.py` after every proof below passed. `make check-receipts` compares it with the checkout.

## Proved

`tlapm` proved every obligation of each module, from an empty cache. `tla-rs` evaluated each assumption in `assumptions.txt` to true, in `RaftTransferAssumptions`.

| Module | Obligations |
|---|---:|
| `RaftTransferConstants` | 0 |
| `RaftTransferProof` | 176 |
| Total | 176 |

## Sources

- Proof `RaftTransferAssumptions.cfg`: `c90671685b1c609e78cb4ae454f772a697deb5b8ae4b7951a700fa574a199fd7`
- Proof `RaftTransferAssumptions.tla`: `785d1700687b59c08593612eddfed703709cf7ac33f4479a6412f5aec99408d7`
- Proof `RaftTransferConstants.tla`: `e423cf32fa78e1c1c533c24964e79977c99557935b1e3d2cf1bb5d6a5ecdc13d`
- Proof `RaftTransferProof.tla`: `7f9279cb7aaf6fc90bc6ae535eeb51538412ca7a1c411c0329fe2e157d99655e`
- Proof `assumptions.txt`: `e657db5f24b7985f5ec8e3048b7bfc9d16f7f078bdc261ea067e4734a3d488c5`
- Module `RaftTransfer.tla`: `b0a551af779c0f0596d96a42e8dcde5406fa445f431ec6a5d579f5315dd59ab1`
- Module `RaftTransferCluster.tla`: `6c6bfe9ec41a5fee0dd7b3ac1104df07a77a3597e94ef31565fb7d3ea7981bee`
- Version `tlapm`: `bfa23dc41e1bd4a2a3f1018c0594bf8754fb331e`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/proofs.txt`: `0b28612bb4309a4cc6375c8fa5dd25a365928faafc43285529418f957e346b1b`

The `tla-rs` version is the one the repository pins, not a reading of the binary that ran. The gate refuses a `tlapm` that reports another version than the one above.
Content: 0d8e5e4ae67e981a23bb6e245a561344b63b24d970ccadb0fbbd3e208c08833a
