# Proof record of `raft/raft_reads`

Written by `scripts/proof-gate.py` after every proof below passed. `make check-receipts` compares it with the checkout.

## Proved

`tlapm` proved every obligation of each module, from an empty cache. `tla-rs` evaluated each assumption in `assumptions.txt` to true, in `RaftReadsAssumptions`.

| Module | Obligations |
|---|---:|
| `RaftReadsConstants` | 0 |
| `RaftReadsFreshInvariant` | 190 |
| `RaftReadsFreshProof` | 424 |
| `RaftReadsMajorities` | 171 |
| `RaftReadsProof` | 172 |
| Total | 957 |

## Sources

- Proof `RaftReadsAssumptions.cfg`: `1daf438ced89cf91bf47b15bcf92afd6b2089aefe6a94c1a519bdcc43c427c1a`
- Proof `RaftReadsAssumptions.tla`: `6f48bfd30f4590f8d1b0a784334b73a976d47c99662f97a92be3236860866095`
- Proof `RaftReadsConstants.tla`: `5b80e70f9c6e6d904c0a40687c7cf72fb738434cd7615883516a873cb27475b8`
- Proof `RaftReadsFreshInvariant.tla`: `ca2ff29356c9e938f56a5b68fd9ac8b5b0c949ade2e1776053d454fedfd2a989`
- Proof `RaftReadsFreshProof.tla`: `90e1f472e2ea3ba91077c6490e07b8a2db2190dcb591e471214f8c74f1f79952`
- Proof `RaftReadsMajorities.tla`: `ff6ecb09795eb1ff1dd86331672ec234b74665b1fdab3c462c59856fc85e070c`
- Proof `RaftReadsProof.tla`: `b5a99b657e64c8c1b16e5262b4c1f398cd65487d9222307921fef630ce4884fb`
- Proof `assumptions.txt`: `1ced7c82cdb4d43663cb332dc524d9f3c527507292aa9d69e0798955b0568745`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Module `RaftReads.tla`: `5d80ceea855c902ceeb889dc1b94f85776eacd85604b9bb66550175b48154506`
- Module `RaftReadsCluster.tla`: `7d899b4d6bdf5a42a7f9c2bc2695c2183e149bd7eafc0cf085173c0d8b495e0e`
- Module `RaftReadsFresh.tla`: `663823fa81ccc3737c86ab559d364c942633861605b54d519aa1a6714db5641d`
- Version `tlapm`: `bfa23dc41e1bd4a2a3f1018c0594bf8754fb331e`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/proofs.txt`: `0b28612bb4309a4cc6375c8fa5dd25a365928faafc43285529418f957e346b1b`

The `tla-rs` version is the one the repository pins, not a reading of the binary that ran. The gate refuses a `tlapm` that reports another version than the one above.
Content: c9c35f37e80f996a5e5bb5b0b689a928ef0fc5b0e56e06634b56b376ea14474f
