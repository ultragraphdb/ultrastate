# Exploration of `raft_terms`

Written by `scripts/example-explore.py --record` from the reports of `raft_terms_check`, after the run passed; a run that fails writes no file.

## Model

- Configuration: `MCRaftClusterTerms1.cfg`, root module `MCRaftClusterTerms1`
- Bounds: N = 3, MaxTerm = 2, MaxLog = 1, MaxValue = 0, Buggy = FALSE

## Claims

Each claim holds within the bounds above.

- **Exploration.** `ultrastate_sweep` explored every reachable state of the generated cluster: 48,278,483 states, 393,686,058 steps, depth 31.
- **Claims of the generated cluster.** `ElectionSafety`, `LogMatching`, `LeaderCompleteness`, `AppliedCommitted` and `StateMachineSafety` hold in every state explored.
- **Obligations.** The generator checked the obligations of the model before it wrote the core.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit: 5,394,882 admitted, 5,394,882 compared.
- **Step agreement on reachable pairs.** They agree on every distinct pair the exploration applies in the first 300,000 states: 4,178 applied, 4,178 compared.

## Not claimed

- Anything outside the bounds.
- A model check of the specification: `tla-rs` did not search the model.
- Equal successors: the successor sets were not compared.
- An invariant or a property of the configuration that no claim above names.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit:

- Configuration `MCRaftClusterTerms1.cfg`: `9c15b83839ed1a40a2109ac8b9f7599948907b4e05942badfca7c6b251f7b8c6`
- Module `MCRaftClusterTerms1.tla`: `873064338f3dad26c494250c6ac2be7fba1ce3198a78b1df6d481976cd99d88f`
- Module `MCRaftCluster.tla`: `a33866cdbce6bc27a4d65de2f3f67e252ed6e7ab074eb8081d99e899ec0fa41f`
- Module `RaftCluster.tla`: `98b7ca62885e17f0e42af1374836f43945aca43e522ae6a1f7d145e95df5eec0`
- Module `RaftServer.tla`: `6982af0d53a4cdedc440cdb464a46664eb018e6ca9d4445eeb19e0bc199cec36`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Core `raft_terms`: `0b3a029da8d51bcb7597008ee1acfddb8364381ee5b261145d2698bca96c0f57`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included; the core counts by the code below the headers of its files.

## Run

- Threads: 11
- obligation_steps: 3.2 s
- steps: 0.5 s
- plain: 16.9 s

Content: 618790938caa7b06d35fd02e9895e31bc039ccd3ded5c7fc5d672e3cdb5ae09f
