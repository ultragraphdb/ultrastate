# Receipt of `raft_transfer`

Written by `raft_transfer_check receipt` from the results of the checks it ran, all of which passed; a run with a failing check writes no receipt. `raft_transfer_check receipt --verify` runs the checks again and fails unless everything above the section "Run" is unchanged. The last line holds the SHA-256 of every byte above that line.

## Model

- Configuration: `MCRaftTransferCluster.cfg`, root module `MCRaftTransferCluster`
- Bounds: N = 2, MaxTerm = 2, Buggy = FALSE
- Invariants: `TypeOK`, `EndsWithItsTerm` and `StandsWhenReady`
- Properties: none

## Claims

Each claim holds within the bounds above.

- **Invariants of the specification.** `TypeOK`, `EndsWithItsTerm` and `StandsWhenReady` hold in every reachable state of the cluster specification. *Model-checked by `tla-rs`* on its 59,535 distinct states (793,639 generated, depth 23 counting the initial state as 1).
- **Initial states.** α maps the generated cluster's initial states onto the specification's: equal as sets under `tla-rs`'s equality. *Checked through the oracle* on 1 initial state.
- **Successors.** The successors of every reachable state of the generated cluster, through α, equal as a set `tla-rs`'s successors of its α under `Next`, and α's inverse gives the state back from its α. *Compared in `tla-rs`'s own search*, on each state it expands: 793,638 successors generated (692,226 distinct), 793,638 from `tla-rs` (692,226 distinct), on all 59,535 states, as many as `ultrastate_sweep` explores of the generated cluster (793,638 steps, depth 22). For the successors, `tla-rs` computes `Step` once on each of its 360 distinct pairs of node and event.
- **α one-to-one.** α maps no two values to one, and α of `init_node(p)` is `InitNode(p)`. *Checked over every value* of each type of at most 2^16 values, each given back by α's inverse: `bool` (2), `Int` (4), `Node` (72), `LocalEvent` (12), `Message` (6), `Event` (18), `NodeOut` (504), `MessageSet` (64), `TermServerServerSet` (4,096), `TermServerSet` (64), `Option<Message>` (7), `[Node; 2]` (5,184); and on the 2 nodes. *Checked on the reachable states*: α's inverse gives each of the 59,535 reachable states back from its α (*Successors*), so no two share an α; and by *Initial states* and *Successors* α maps them onto the 59,535 distinct states of `tla-rs`, as many.
- **Bisimulation.** α is a one-to-one map of the generated cluster's reachable states onto the specification's that maps the initial states to the initial states and the successors of each state to those of its image: a bisimulation of the two reachable state graphs. *Follows from* *Initial states*, *Successors* and *α one-to-one*.
- **Claims of the generated cluster.** Through α, `TypeOK`, `EndsWithItsTerm` and `StandsWhenReady` hold in every reachable state of the generated cluster. *Follows from* the claims of the specification and *Bisimulation*. The exploration also checks `EndsWithItsTerm` and `StandsWhenReady` on the generated cluster itself, as the core translates it: none violated.
- **Step agreement on the reachable pairs.** The generated `step` and `Step` agree, through α on the next state and the outbox, on every distinct pair of node and event the exploration applies. *Explored by `ultrastate_sweep`* and *compared by `tla-rs`*: 360 pairs applied, 360 checked.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit, each decoded by α's inverse and given back by α. *Checked through `tla-rs`*: 240,414 pairs, 207 of the arms' joint checks, 207 of these again with the unread fields at other values, 0 representing abstracted calls, 240,000 of the read-set checks.
- **Step agreement on every pair.** The generated `step` and `Step` agree on every node of `Node`, reachable or not, and every event of `Event`. *Follows from* *Step agreement on the obligations' pairs*, which hold every value of the fields an arm reads, and from two analyses: `ultrastate_tla` finds the fields each arm of `Step` reads, and `ultrastate_reads` finds in the core's source that each of the 6 arms of `step` reads no other. `docs/PROOF_TRANSFER.md` of ultrastate gives the argument.
- **Obligations.** Every arm of `Step` evaluates, keeps the node in `Node`, and sends at most the outbox's capacity of messages, each in `Message`, on every type-admitted node and every event of its tag. *Checked by `ultrastate_tla`'s obligations* with their default settings and a budget of 200,000,000 evaluations a check, arm by arm:
  - `Raft`: 108 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Transfer`: 24 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Holds`: 36 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Abort`: 1 pairs jointly; its read set confirmed on 20,000 random nodes
  - `TimeoutNow`: 36 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Restart`: 2 pairs jointly; its read set confirmed on 20,000 random nodes
- **The checks catch a deliberate bug.** The control `raft_transfer_bug_check`, generated from the model N = 2, MaxTerm = 2, Buggy = TRUE, fails both checks held to this model: step agreement ("step and Step disagree") and the successor sets ("the successors of RaftTransferCluster { nodes: [Node { me: 0, term: 0, leads: true, target: 1, stand…"); held to its own model, both pass, step agreement at the bound of 20000 states and the successor sets at the bound of 20000 states. *Run* on one thread, each check bounded at 20,000 states.

## Disagreements

None. `tla-rs` found no invariant or property violated, α no failure, and the obligations none; `step` and `Step` agree on all 360 reachable pairs and all 240,414 pairs the obligations admit; the initial states agree, and so do the successors of all 59,535 reachable states.

## Not claimed

- Anything outside the bounds: the model's constants at other values.
- Liveness: no property of the model has a temporal part beyond its state predicates and actions.
- Freedom from deadlock: the model does not check it.
- A proof: this run checks no TLAPS proof.
- α one-to-one on values no reachable state holds of the types not enumerated: `RaftTransferCluster` (more than 2^16 values).
- The analyses of the fields each arm reads, of the specification in `ultrastate_tla` and of the core's source in `ultrastate_reads`, are trusted: *Step agreement on every pair* rests on them. The read-set checks test both on random nodes.
- Fingerprints are assumed not to collide on both sides at once: the exploration tells states apart by a 64-bit fingerprint, and `tla-rs` by TLC's. A collision on one side drops a reachable state there, which the equal counts of 59,535 states on each side rule out.
- No `unsafe`, no allocation, no overflow and no implicit panic in the core: they hold by construction, through the generator and the core's attributes and lints, which the build checks, not this run.
- `tla-rs`, as checker and as oracle, and rustc are trusted. The conformance gate (`make conformance`) holds `tla-rs` to TLC's recorded results, outside this run.
- That the checks catch bugs other than the control's.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit. `make check-receipts` of ultrastate compares them with the files in the checkout:

- Configuration `MCRaftTransferCluster.cfg`: `a1c0b2ac1535ed05945af977bc010e9678ce62feb1751491d59f80f6b44407dc`
- Module `MCRaftTransferCluster.tla`: `cede129a509e3b7262b4c123fcca0dde440d925d8cfaf290c152567d6a1cc2c9`
- Module `RaftTransferCluster.tla`: `6c6bfe9ec41a5fee0dd7b3ac1104df07a77a3597e94ef31565fb7d3ea7981bee`
- Module `RaftTransfer.tla`: `b0a551af779c0f0596d96a42e8dcde5406fa445f431ec6a5d579f5315dd59ab1`
- Core `raft_transfer`: `d8d60d6f231029e1e765f9bfc232d96bf829b46d2d17156b85fc11c31b0d2df7`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included. The core counts by the code of its 36 files below their headers: its SHA-256 is that of one line `<sha256>  <path>` for each, in the order of the paths.

## Run

For information: `--verify` does not compare it.

- Check crate: `raft_transfer_check`, 79 files, SHA-256 `b26993137adee6b35e6ba41aec0cdf344fb43315251d7582d613f557c810014b`
- Generator: `ultrastate_codegen 0.1.0 (gen)`: 115 files
- Parser: `tla-rs f1f6c668965d`: 115 files
- Inputs: `sha256 241e20190c7462ed5db430fb3bb15f5c872bdea2b7a1eff6ac6f8daa37b588a3`: 115 files
- Obligations: `checked, budget 200000000`: 115 files
- Threads: 16
- alpha: 0.0 s
- obligations: 0.1 s
- obligation_steps: 0.2 s
- control: 2.5 s
- steps: 0.1 s
- tla-rs and edges: 1.1 s
- Total: 4.0 s

Content: 0d38e0a6be96db55ec3a668e7ed46ab53b674a8dfad0bed283f0805c1e07cc50
