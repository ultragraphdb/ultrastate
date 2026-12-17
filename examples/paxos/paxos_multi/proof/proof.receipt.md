# Proof record of `paxos/paxos_multi`

Written by `scripts/proof-gate.py` after every proof below passed. `make check-receipts` compares it with the checkout.

## Proved

`tlapm` proved every obligation of each module, from an empty cache. `tla-rs` evaluated each assumption in `assumptions.txt` to true, in `ParliamentAssumptions`.

| Module | Obligations |
|---|---:|
| `ParliamentInvariant` | 0 |
| `ParliamentLedger` | 455 |
| `ParliamentMajorities` | 64 |
| `ParliamentMessages` | 422 |
| `ParliamentMoves` | 70 |
| `ParliamentProof` | 144 |
| `ParliamentStable` | 188 |
| `ParliamentSteps` | 311 |
| Total | 1,654 |

## Sources

- Proof `ParliamentAssumptions.cfg`: `25db949be993a2e4f4d2a2b96a8134f49bdebf2b79fd1222a3670c5250cc0f9b`
- Proof `ParliamentAssumptions.tla`: `753f675408a7161dfbf1b5a1c4d06f0db08d072ab73deaaaa4b9a34d74a6f5dd`
- Proof `ParliamentInvariant.tla`: `6d3c37d4195d44bd08b3d93840750cac7ef8dbe6737372551ed84994a4379168`
- Proof `ParliamentLedger.tla`: `1f23272884e266e60b7968b37347983fc292fed7e8c1fd267287283975b2471f`
- Proof `ParliamentMajorities.tla`: `882eb9a964d882cd39b641a6f54b07d96fbf53f0f3a09a684f85bfb259d1712f`
- Proof `ParliamentMessages.tla`: `1227ac60be9fc3ab2f1382127f8c9457023e0217ee89f643afbdddf58dc9f516`
- Proof `ParliamentMoves.tla`: `c95fda8077035c4d0aa6854903d54c88154b75dde30e068e2be42400d88f5797`
- Proof `ParliamentProof.tla`: `5311e328c3f50fe712ea2d7427949a8802aa6d26d6d143a29a73ad725b1f4bb8`
- Proof `ParliamentStable.tla`: `c4e4816aeebe71603f7f3f8509f1233abffb992527e1e921f32786b537050d64`
- Proof `ParliamentSteps.tla`: `1e0b980504de5eb89afb96d4abbc404d7d5eef5ddeb0e4608389d1346dadb2ab`
- Proof `assumptions.txt`: `4b83c9163eee4efb5dfd550f2ef26e065479960c9b879593980af109e03ac106`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Module `ParliamentCluster.tla`: `55d6e2ef23cacf5bb3588c73e81281dfaa624297d3fa7cb2b362b0e374dd134d`
- Module `ParliamentLegislator.tla`: `8126cf8f0eb106bbdd5297ec37149a7b0ec30745f3fdbfefd28c8dd2fe19d319`
- Version `tlapm`: `bfa23dc41e1bd4a2a3f1018c0594bf8754fb331e`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/proofs.txt`: `0b28612bb4309a4cc6375c8fa5dd25a365928faafc43285529418f957e346b1b`

The `tla-rs` version is the one the repository pins, not a reading of the binary that ran. The gate refuses a `tlapm` that reports another version than the one above.
Content: dc8d5667ace83971d36470943cb26dd0745f3f9293b1a0b91ed0a62878b490db
