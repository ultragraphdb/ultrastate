# Proof record of `vsr`

Written by `scripts/proof-gate.py` after every proof below passed. `make check-receipts` compares it with the checkout.

## Proved

`tlapm` proved every obligation of each module, from an empty cache. `tla-rs` evaluated each assumption in `assumptions.txt` to true, in `VsrAssumptions`.

| Module | Obligations |
|---|---:|
| `VsrEvents` | 229 |
| `VsrHistory` | 108 |
| `VsrInvariant` | 0 |
| `VsrJoins` | 144 |
| `VsrMoves` | 313 |
| `VsrProof` | 291 |
| `VsrRecovery` | 321 |
| `VsrStarts` | 356 |
| `VsrSteps` | 194 |
| `VsrTakes` | 275 |
| `VsrViewChange` | 429 |
| `VsrViews` | 207 |
| Total | 2,867 |

## Sources

- Proof `VsrAssumptions.cfg`: `5ac2f2c29dfff236d44badfed875c3f214a35a45000b3a0b5728dfb6feb5e465`
- Proof `VsrAssumptions.tla`: `d754f4e77487dcf1d1a844260261507f4020dcb457f6e9fc9d2f846aaf0298ba`
- Proof `VsrEvents.tla`: `c0784ad0c84db1ca928fa7ff3b4f40f7d3d3af07d788968b8719e8c54e495f17`
- Proof `VsrHistory.tla`: `e5d9c0e790323ff6480bbb3cbd49600bc5125f935b244258f997d8c51a4f7424`
- Proof `VsrInvariant.tla`: `9d6943996445835a9847104b17a135d2ec582a68794dcbf6bc0770dd271e3da6`
- Proof `VsrJoins.tla`: `2abc059652e39bf9016bf76ed85a1e05c4ea379b03643977e170a3dfade00c8f`
- Proof `VsrMoves.tla`: `9c8bf2b36f2e74cd4c430de1154a9309b4cd5166f543e73b7c1473222e517bc6`
- Proof `VsrProof.tla`: `f99a7424b75b765cb11a7527f79668b558d4e6a4d955c2edcc9e04264237ca86`
- Proof `VsrRecovery.tla`: `b05e72cfae2fb57964204b275b5c41380a0bc9308f24426313eefabb3f6e45ec`
- Proof `VsrStarts.tla`: `a1b87453283c38df63f3afd77a8f3e0c7549bbc2287d7b603bd045dfc8b3cb16`
- Proof `VsrSteps.tla`: `d5aa519585a6890fba269ee9d256ea9fb952935dea1b5c10cd9f887927324e6d`
- Proof `VsrTakes.tla`: `70873c06dfb51e27a1af989dc804de6df0de25b467c0e9889e22218058dfdf09`
- Proof `VsrViewChange.tla`: `898ec942c697f181ba9537abb90ab6ed583f3e159ac1cf9961f287f26bdf2886`
- Proof `VsrViews.tla`: `4b82e70ed9ec416e1792a9aa9279730d25bc6f224135090ce2dac73afaae3fa9`
- Proof `assumptions.txt`: `afd1c444bcfac4d0fdfca4fd01f57d219295214fc7016fa56966c846520d1bb1`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Module `VsrCluster.tla`: `0e5b3cb5c74561767d5437f0672fc659d340b74157fa7c8b3d95604fb5f38bd4`
- Module `VsrReplica.tla`: `5422806085cb1a9a6a1178f14822fb5f384851d83dc928e1c8d18e3b4fe95e76`
- Version `tlapm`: `bfa23dc41e1bd4a2a3f1018c0594bf8754fb331e`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/proofs.txt`: `0b28612bb4309a4cc6375c8fa5dd25a365928faafc43285529418f957e346b1b`

The `tla-rs` version is the one the repository pins, not a reading of the binary that ran. The gate refuses a `tlapm` that reports another version than the one above.
Content: cd543995c2cc88a49c04acca6582fd232c626ac0ad54a37f663ed343d27d63e4
