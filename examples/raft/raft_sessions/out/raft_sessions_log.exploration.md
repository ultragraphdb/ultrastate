# Exploration of `raft_sessions_log`

Written by `scripts/example-explore.py --record` from the reports of `raft_sessions_log_check`, after the run passed; a run that fails writes no file.

## Model

- Configuration: `MCRaftSessionsClusterLog.cfg`, root module `MCRaftSessionsClusterLog`
- Bounds: N = 2, MaxClient = 0, MaxSerial = 2, MaxIndex = 3, Buggy = FALSE

## Claims

Each claim holds within the bounds above.

- **Exploration.** `ultrastate_sweep` explored every reachable state of the generated cluster: 45,422,268 states, 411,747,768 steps, depth 29.
- **Claims of the generated cluster.** `RunsOnce`, `SameEffect` and `NothingLost` hold in every state explored.
- **Obligations.** The generator checked the obligations of the model before it wrote the core.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit: 160,676 admitted, 160,676 compared.
- **Step agreement on reachable pairs.** They agree on every distinct pair the exploration applies in the first 300,000 states: 264 applied, 264 compared.

## Not claimed

- Anything outside the bounds.
- A model check of the specification: `tla-rs` did not search the model.
- Equal successors: the successor sets were not compared.
- An invariant or a property of the configuration that no claim above names.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit:

- Configuration `MCRaftSessionsClusterLog.cfg`: `59f804df38debb20b4e272f042271ea3a319ae1c4e6d6283a48e797ed3faa4f8`
- Module `MCRaftSessionsClusterLog.tla`: `3a74926816db0a02d0013f005e35dda2b16a5b3d7841380581a0a6bd06b1b44a`
- Module `RaftSessionsCluster.tla`: `21150f1abcbb6a77b8f7b90e166701d1ba27c6c2e953ef667d52b00f9a8c5659`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Module `RaftSessions.tla`: `f419b1272a37031cd7376bc673198997af9b9c5ad720f844460af39889199c91`
- Core `raft_sessions_log`: `ffa6bde1f368971ba0a9c534538ee8f0a5b4d1fca13de73ce2baf334180baf24`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included; the core counts by the code below the headers of its files.

## Run

- Threads: 16
- obligation_steps: 0.1 s
- steps: 0.3 s
- plain: 13.2 s

Content: 080224b46911d9c3cda3fa20ef6c39c0e0daa13cf20a030e64ccf78a29ed147b
