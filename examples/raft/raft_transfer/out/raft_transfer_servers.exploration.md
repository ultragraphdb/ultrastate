# Exploration of `raft_transfer_servers`

Written by `scripts/example-explore.py --record` from the reports of `raft_transfer_servers_check`, after the run passed; a run that fails writes no file.

## Model

- Configuration: `MCRaftTransferClusterServers.cfg`, root module `MCRaftTransferClusterServers`
- Bounds: N = 3, MaxTerm = 1, Buggy = FALSE

## Claims

Each claim holds within the bounds above.

- **Exploration.** `ultrastate_sweep` explored every reachable state of the generated cluster: 43,062,278 states, 647,066,070 steps, depth 36.
- **Claims of the generated cluster.** `EndsWithItsTerm` and `StandsWhenReady` hold in every state explored.
- **Obligations.** The generator checked the obligations of the model before it wrote the core.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit: 240,424 admitted, 240,424 compared.
- **Step agreement on reachable pairs.** They agree on every distinct pair the exploration applies in the first 300,000 states: 420 applied, 420 compared.

## Not claimed

- Anything outside the bounds.
- A model check of the specification: `tla-rs` did not search the model.
- Equal successors: the successor sets were not compared.
- An invariant or a property of the configuration that no claim above names.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit:

- Configuration `MCRaftTransferClusterServers.cfg`: `79b78066311bcecd955349afb2ea2d0a6298bf18a734d34985f55f637966052b`
- Module `MCRaftTransferClusterServers.tla`: `251dd1e70a1ab66aa2e2812e0c6351f4f0429d0abe996e3c1521763588f8be82`
- Module `RaftTransferCluster.tla`: `6c6bfe9ec41a5fee0dd7b3ac1104df07a77a3597e94ef31565fb7d3ea7981bee`
- Module `RaftTransfer.tla`: `b0a551af779c0f0596d96a42e8dcde5406fa445f431ec6a5d579f5315dd59ab1`
- Core `raft_transfer_servers`: `ee911d949b27be7b7419ce1af961c3b9cbca40bd9020bffa7c0415d10f9b567e`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included; the core counts by the code below the headers of its files.

## Run

- Threads: 16
- obligation_steps: 0.2 s
- steps: 0.8 s
- plain: 14.7 s

Content: 7903c0f3b230fb0cd7e29926afb446c92b247b3756ab66d6285fc2f50b2407dc
