# Exploration of `raft_reads_terms`

Written by `scripts/example-explore.py --record` from the reports of `raft_reads_terms_check`, after the run passed; a run that fails writes no file.

## Model

- Configuration: `MCRaftReadsClusterTerms.cfg`, root module `MCRaftReadsClusterTerms`
- Bounds: N = 2, MaxTerm = 2, MaxIndex = 1, MaxRead = 2, Buggy = FALSE

## Claims

Each claim holds within the bounds above.

- **Exploration.** `ultrastate_sweep` explored every reachable state of the generated cluster: 240,100 states, 3,189,900 steps, depth 37.
- **Claims of the generated cluster.** `MajorityWasStillThere` and `EndsWithItsTerm` hold in every state explored.
- **Obligations.** The generator checked the obligations of the model before it wrote the core.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit: 209,112 admitted, 209,112 compared.
- **Step agreement on reachable pairs.** They agree on every distinct pair the exploration applies in all 240,100 states: 448 applied, 448 compared.

## Not claimed

- Anything outside the bounds.
- A model check of the specification: `tla-rs` did not search the model.
- Equal successors: the successor sets were not compared.
- An invariant or a property of the configuration that no claim above names.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit:

- Configuration `MCRaftReadsClusterTerms.cfg`: `a930db4634cc6a570c31f19abb539b204d683ac2a27a5a841cc9686e62206ac7`
- Module `MCRaftReadsClusterTerms.tla`: `bb63028a718401c7d64bcf46a7f1d2aa85a7369dd57f80e48587c936dcdfd0ef`
- Module `RaftReadsCluster.tla`: `7d899b4d6bdf5a42a7f9c2bc2695c2183e149bd7eafc0cf085173c0d8b495e0e`
- Module `RaftReads.tla`: `5d80ceea855c902ceeb889dc1b94f85776eacd85604b9bb66550175b48154506`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Core `raft_reads_terms`: `62bed92f7e0bf9f978e4dab2e4703f853553b0180da3c1eb3b9d2b540107720d`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included; the core counts by the code below the headers of its files.

## Run

- Threads: 16
- obligation_steps: 0.2 s
- steps: 0.5 s
- plain: 0.1 s

Content: 91913f32973c568f00bc1f4bbb98105c5e7cc4d3c5242e5f4a78974b80bad3b1
