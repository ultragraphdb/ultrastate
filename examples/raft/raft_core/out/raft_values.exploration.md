# Exploration of `raft_values`

Written by `scripts/example-explore.py --record` from the reports of `raft_values_check`, after the run passed; a run that fails writes no file.

## Model

- Configuration: `MCRaftClusterValues.cfg`, root module `MCRaftClusterValues`
- Bounds: N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 1, Buggy = FALSE

## Claims

Each claim holds within the bounds above.

- **Exploration.** `ultrastate_sweep` explored every reachable state of the generated cluster: 1,601,781 states, 13,191,507 steps, depth 24.
- **Claims of the generated cluster.** `ElectionSafety`, `LogMatching`, `LeaderCompleteness`, `AppliedCommitted` and `StateMachineSafety` hold in every state explored.
- **Obligations.** The generator checked the obligations of the model before it wrote the core.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit: 203,575,962 admitted, 203,575,962 compared.
- **Step agreement on reachable pairs.** They agree on every distinct pair the exploration applies in the first 300,000 states: 9,050 applied, 9,050 compared.

## Not claimed

- Anything outside the bounds.
- A model check of the specification: `tla-rs` did not search the model.
- Equal successors: the successor sets were not compared.
- An invariant or a property of the configuration that no claim above names.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit:

- Configuration `MCRaftClusterValues.cfg`: `caf0786377908024065e7054d6f52b56cb904eadc2f351f775275e9fd94fd33f`
- Module `MCRaftClusterValues.tla`: `85ce752e57b4484c17accd80b5f0482dc2b8774a5776919d3a4075ffdb1782f8`
- Module `MCRaftCluster.tla`: `a33866cdbce6bc27a4d65de2f3f67e252ed6e7ab074eb8081d99e899ec0fa41f`
- Module `RaftCluster.tla`: `98b7ca62885e17f0e42af1374836f43945aca43e522ae6a1f7d145e95df5eec0`
- Module `RaftServer.tla`: `6982af0d53a4cdedc440cdb464a46664eb018e6ca9d4445eeb19e0bc199cec36`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Core `raft_values`: `79a3e111532ea3dabffa21113ac9c70fac119e6e78879d167caacf23378ec5f2`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included; the core counts by the code below the headers of its files.

## Run

- Threads: 11
- obligation_steps: 117.2 s
- steps: 0.9 s
- plain: 1.3 s

Content: 3b8adda05d4a4b48ade0e26587d6dd31a124e9feb2ff411feedfece90ac833d4
