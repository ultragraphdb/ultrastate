# Proof record of `paxos/paxos_single`

Written by `scripts/proof-gate.py` after every proof below passed. `make check-receipts` compares it with the checkout.

## Proved

`tlapm` proved every obligation of each module, from an empty cache. `tla-rs` evaluated each assumption in `assumptions.txt` to true, in `SynodAssumptions`, `VotingAssumptions`.

| Module | Obligations |
|---|---:|
| `SynodBallots` | 395 |
| `SynodInvariant` | 0 |
| `SynodMajorities` | 94 |
| `SynodMessages` | 253 |
| `SynodProof` | 161 |
| `SynodStable` | 173 |
| `SynodSteps` | 251 |
| `VotingProof` | 197 |
| Total | 1,524 |

## Sources

- Proof `SynodAssumptions.cfg`: `cbe6781659d955c8377d1b80c7a4a93c31d4710204e578e83c4f8576fd62bc17`
- Proof `SynodAssumptions.tla`: `b3dedbf36d75626a41a6d79303a01fcf15be3fc799e6a7f9e00d2f5c559c81da`
- Proof `SynodBallots.tla`: `5b97a9b1ff0d5d480de892e132168eaeedc4b9bc89b427bbde7f54f02a259569`
- Proof `SynodInvariant.tla`: `ad4af04c896026ffd12c3b6618c4019c52cc59f03ba289f4672bd87dca8a1595`
- Proof `SynodMajorities.tla`: `f250d57a328e7a3ce6b11e74c2abd91bbcef00ff5c75a436f8d3b3e04834e139`
- Proof `SynodMessages.tla`: `d2a15a7b15c0118528f7f114b6ad7b4ae5828be156fa6a6e699e050f7791df20`
- Proof `SynodProof.tla`: `e914efe8fa3a9aa4b82bfd4b691ef28439d468364722497135eddfccb18a4754`
- Proof `SynodStable.tla`: `067a24098dcbc9497ffb1cd2796d3233b4e7babaf7129a75025d6f93426df653`
- Proof `SynodSteps.tla`: `80b65d0f0dc140799cab27c1f3ec1dd9c5343d11229bbef2e58589a69c3f91ac`
- Proof `VotingAssumptions.cfg`: `0f48898e68c55684b6faa734fdb383f5ed719b9e30ac9d1af8eca8cc9e8e872c`
- Proof `VotingAssumptions.tla`: `f4fd9ef8ef06917d24bfef3ebedc0817776759b35d249d4119ae825f9805697a`
- Proof `VotingProof.tla`: `f983f3ad19c768744872ce5290e13d86c6f484a135b4b3d4bf533c0c19ff127a`
- Proof `assumptions.txt`: `645316dca7da35616c554af5e16698a02127276b7dac8c3791a6481288fec018`
- Module `Consensus.tla`: `c5c181338db9d7489da158daaead6e8ed47b91ca5802f64ecab02dfd379f8e21`
- Module `SynodCluster.tla`: `e4f598565228b6761bca6a1fa87069e6761d85485c295209ac5e1be72c845ad3`
- Module `SynodPriest.tla`: `7c9a5fa565e23fc55d508e5cfa3e26d456d3ef62172f1c82146c4a7ac1f84832`
- Module `Voting.tla`: `636453a0291c87ba29d5fa768aef77e6bb58fdab22a088250224a93cdf1138d9`
- Version `tlapm`: `bfa23dc41e1bd4a2a3f1018c0594bf8754fb331e`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/proofs.txt`: `0b28612bb4309a4cc6375c8fa5dd25a365928faafc43285529418f957e346b1b`

The `tla-rs` version is the one the repository pins, not a reading of the binary that ran. The gate refuses a `tlapm` that reports another version than the one above.
Content: f0758df6953c39dfc494cc05845656b7812853f668f18208d9a6323c45c80b3a
