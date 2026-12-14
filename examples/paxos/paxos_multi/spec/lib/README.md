# Modules the specification imports

Copied unchanged from these repositories, at these commits:

| Module | Repository | Commit | License |
|---|---|---|---|
| `Voting`, `Consensus` | [tlaplus/Examples](https://github.com/tlaplus/Examples), `specifications/Paxos/` | `efba04f0a2b0bafea3959d7564c0a3d4019b1cea` | MIT, Copyright (c) 2016 The TLA+ project and other contributors |
| `TLAPS`, `FiniteSetTheorems`, `WellFoundedInduction`, `NaturalsInduction` | [tlaplus/tlapm](https://github.com/tlaplus/tlapm), `library/` | `451dd89d5e44c90dbb97b649e790fda98c05098e` | BSD-2-Clause, Copyright (c) 2008 INRIA and Microsoft Corporation, (c) 2023 Linux Foundation |
| `Functions`, `Folds` | [tlaplus/CommunityModules](https://github.com/tlaplus/CommunityModules), `modules/` | `debd73dfc00836b85ce6691ca6a1273c4308f68c` | MIT, Copyright (c) 2019 TLA+ |
| `BoundedSeq` | this repository, `crates/ultrastate_tla/tla/BoundedSeq.tla` | — | Apache-2.0 |

`MCParliamentCluster` refines one instance of `Voting` for each decree
number. `Voting` instantiates `Consensus`; `TLAPS`, `FiniteSetTheorems`,
`WellFoundedInduction`, `NaturalsInduction`, `Functions` and `Folds` are
imported by these two and hold the proofs' lemmas, which the model checker
parses but does not use. `ParliamentLegislator` declares its outbox with
`BoundedSeq`'s `BSeq`.
