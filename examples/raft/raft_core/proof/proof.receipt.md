# Proof record of `raft/raft_core`

Written by `scripts/proof-gate.py` after every proof below passed. `make check-receipts` compares it with the checkout.

## Proved

`tlapm` proved every obligation of each module, from an empty cache. `tla-rs` evaluated each assumption in `assumptions.txt` to true, in `RaftAssumptions`.

| Module | Obligations |
|---|---:|
| `RaftAppends` | 359 |
| `RaftCommands` | 179 |
| `RaftCommits` | 195 |
| `RaftElections` | 324 |
| `RaftEvents` | 262 |
| `RaftFollowers` | 331 |
| `RaftInvariant` | 0 |
| `RaftLeaders` | 301 |
| `RaftLogs` | 182 |
| `RaftPromises` | 236 |
| `RaftProof` | 339 |
| `RaftReports` | 230 |
| `RaftServers` | 276 |
| `RaftSteps` | 313 |
| Total | 3,527 |

## Sources

- Proof `RaftAppends.tla`: `f2d535c8f0648343a46fa016f4576dfd9105290124c588315e7eed0540f8af4c`
- Proof `RaftAssumptions.cfg`: `64e0dd439c2abd2a7e748f291c0483c4ed60f34041196c92b9ab2732bbed6041`
- Proof `RaftAssumptions.tla`: `b1dfdf1d2b9d2f447901e8ffae6491c6f59db0b0dadb3b76f494a09480af3186`
- Proof `RaftCommands.tla`: `bac2233c64942c3df293e587d4c50eb27a4ce31578e8e88bef83023fdfe8cac0`
- Proof `RaftCommits.tla`: `610b7110361125c8813e270adadfff1c357f0e9369162c551783513f828ae2db`
- Proof `RaftElections.tla`: `c5b6c9a276d3b1b9434962cfe0da695f083c0a06f6f49909affda039035ddab4`
- Proof `RaftEvents.tla`: `8296e7814972bb05404c3c171f78a42f46c48706ba0a73cb3f8a0599c6929844`
- Proof `RaftFollowers.tla`: `d6d3a09711dd4ee61e49548f361a749fc264b6ec15058f030e3c20650131eeeb`
- Proof `RaftInvariant.tla`: `18707e10f60de1a2853b6817c616c3e2fa1cf85075bce1ea57c65eb934be362b`
- Proof `RaftLeaders.tla`: `0c0f1533b8963457e4e08013a0c55360eac4f7afa9d753b6d1cdc21a633c208b`
- Proof `RaftLogs.tla`: `9fd875a21c5b2b8052ae2a58e8e2812b76100d00d5df3c2888f1a7578d6d7e12`
- Proof `RaftPromises.tla`: `728dc2c2159e559bed0567ddfc55d98a046364fc7c3e971d066ac33c1ea6c584`
- Proof `RaftProof.tla`: `44adec17843b355be5b60e64e51ce66de18eaded645839a3a36710a4b79167a9`
- Proof `RaftReports.tla`: `abe0a1fd1477af2793b538978a471c1eb90ee4ac8635974a190a978f498c64a4`
- Proof `RaftServers.tla`: `5811a9afd9721527592cee5155bcad82b5415d39101fa2a2dc92a8c8e066bb97`
- Proof `RaftSteps.tla`: `e9fb8e67edde5603c699a71bf4d5d1c0ad5d3eac76a7c358a9aa80e4644e9284`
- Proof `assumptions.txt`: `958795829720453606c7324aaa1b3710ef4b27241a51bb85f4860102d4e004d1`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Module `RaftCluster.tla`: `ded8866c1bf07af0f20158b01d8c0e1cdd4d630eee84de6e935f88141881e3a4`
- Module `RaftServer.tla`: `6982af0d53a4cdedc440cdb464a46664eb018e6ca9d4445eeb19e0bc199cec36`
- Version `tlapm`: `bfa23dc41e1bd4a2a3f1018c0594bf8754fb331e`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/proofs.txt`: `0b28612bb4309a4cc6375c8fa5dd25a365928faafc43285529418f957e346b1b`

The `tla-rs` version is the one the repository pins, not a reading of the binary that ran. The gate refuses a `tlapm` that reports another version than the one above.
Content: db74e0ebe8dac1990c176a4473b8dee0e4cf5b0fb79d86077a66cc23ce37b5d8
