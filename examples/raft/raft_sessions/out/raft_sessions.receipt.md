# Receipt of `raft_sessions`

Written by `raft_sessions_check receipt` from the results of the checks it ran, all of which passed; a run with a failing check writes no receipt. `raft_sessions_check receipt --verify` runs the checks again and fails unless everything above the section "Run" is unchanged. The last line holds the SHA-256 of every byte above that line.

## Model

- Configuration: `MCRaftSessionsCluster.cfg`, root module `MCRaftSessionsCluster`
- Bounds: N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = FALSE
- Invariants: `TypeOK`, `RunsOnce`, `SameEffect` and `NothingLost`
- Properties: none

## Claims

Each claim holds within the bounds above.

- **Invariants of the specification.** `TypeOK`, `RunsOnce`, `SameEffect` and `NothingLost` hold in every reachable state of the cluster specification. *Model-checked by `tla-rs`* on its 1,105,900 distinct states (8,322,217 generated, depth 24 counting the initial state as 1).
- **Initial states.** α maps the generated cluster's initial states onto the specification's: equal as sets under `tla-rs`'s equality. *Checked through the oracle* on 1 initial state.
- **Successors.** The successors of every reachable state of the generated cluster, through α, equal as a set `tla-rs`'s successors of its α under `Next`, and α's inverse gives the state back from its α. *Compared in `tla-rs`'s own search*, on each state it expands: 8,322,216 successors generated (7,724,532 distinct), 8,322,216 from `tla-rs` (7,724,532 distinct), on all 1,105,900 states, as many as `ultrastate_sweep` explores of the generated cluster (8,322,216 steps, depth 23). For the successors, `tla-rs` computes `Step` once on each of its 198 distinct pairs of node and event.
- **α one-to-one.** α maps no two values to one, and α of `init_node(p)` is `InitNode(p)`. *Checked over every value* of each type of at most 2^16 values, each given back by α's inverse: `bool` (2), `Int` (3), `Set` (8), `Node` (48), `LocalEvent` (5), `Message` (24), `Event` (29), `NodeOut` (1,200), `Command` (2), `CommandSeq2` (7), `[Int; 2]` (4), `Option<Message>` (25), `[Node; 2]` (2,304); and on the 2 nodes. *Checked on the reachable states*: α's inverse gives each of the 1,105,900 reachable states back from its α (*Successors*), so no two share an α; and by *Initial states* and *Successors* α maps them onto the 1,105,900 distinct states of `tla-rs`, as many.
- **Bisimulation.** α is a one-to-one map of the generated cluster's reachable states onto the specification's that maps the initial states to the initial states and the successors of each state to those of its image: a bisimulation of the two reachable state graphs. *Follows from* *Initial states*, *Successors* and *α one-to-one*.
- **Claims of the generated cluster.** Through α, `TypeOK`, `RunsOnce`, `SameEffect` and `NothingLost` hold in every reachable state of the generated cluster. *Follows from* the claims of the specification and *Bisimulation*. The exploration also checks `RunsOnce`, `SameEffect` and `NothingLost` on the generated cluster itself, as the core translates it: none violated.
- **Step agreement on the reachable pairs.** The generated `step` and `Step` agree, through α on the next state and the outbox, on every distinct pair of node and event the exploration applies. *Explored by `ultrastate_sweep`* and *compared by `tla-rs`*: 198 pairs applied, 198 checked.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit, each decoded by α's inverse and given back by α. *Checked through `tla-rs`*: 160,676 pairs, 338 of the arms' joint checks, 338 of these again with the unread fields at other values, 0 representing abstracted calls, 160,000 of the read-set checks.
- **Step agreement on every pair.** The generated `step` and `Step` agree on every node of `Node`, reachable or not, and every event of `Event`. *Follows from* *Step agreement on the obligations' pairs*, which hold every value of the fields an arm reads, and from two analyses: `ultrastate_tla` finds the fields each arm of `Step` reads, and `ultrastate_reads` finds in the core's source that each of the 4 arms of `step` reads no other. `docs/PROOF_TRANSFER.md` of ultrastate gives the argument.
- **Obligations.** Every arm of `Step` evaluates, keeps the node in `Node`, and sends at most the outbox's capacity of messages, each in `Message`, on every type-admitted node and every event of its tag. *Checked by `ultrastate_tla`'s obligations* with their default settings and a budget of 200,000,000 evaluations a check, arm by arm:
  - `Apply`: 24 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Ship`: 24 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Snapshot`: 288 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Restart`: 2 pairs jointly; its read set confirmed on 20,000 random nodes
- **The checks catch a deliberate bug.** The control `raft_sessions_bug_check`, generated from the model N = 2, MaxClient = 1, MaxSerial = 1, MaxIndex = 2, Buggy = TRUE, fails both checks held to this model: step agreement ("step and Step disagree") and the successor sets ("the successors of RaftSessionsCluster { nodes: [Node { me: 0, at: 1, last: [1, 0], run: true }, Node…"); held to its own model, both pass, step agreement at the bound of 20000 states and the successor sets at the bound of 20000 states. *Run* on one thread, each check bounded at 20,000 states.

## Disagreements

None. `tla-rs` found no invariant or property violated, α no failure, and the obligations none; `step` and `Step` agree on all 198 reachable pairs and all 160,676 pairs the obligations admit; the initial states agree, and so do the successors of all 1,105,900 reachable states.

## Not claimed

- Anything outside the bounds: the model's constants at other values.
- Liveness: no property of the model has a temporal part beyond its state predicates and actions.
- Freedom from deadlock: the model does not check it.
- A proof: this run checks no TLAPS proof.
- α one-to-one on values no reachable state holds of the types not enumerated: `MessageSet` (more than 2^16 values), `RaftSessionsCluster` (more than 2^16 values).
- The analyses of the fields each arm reads, of the specification in `ultrastate_tla` and of the core's source in `ultrastate_reads`, are trusted: *Step agreement on every pair* rests on them. The read-set checks test both on random nodes.
- Fingerprints are assumed not to collide on both sides at once: the exploration tells states apart by a 64-bit fingerprint, and `tla-rs` by TLC's. A collision on one side drops a reachable state there, which the equal counts of 1,105,900 states on each side rule out.
- No `unsafe`, no allocation, no overflow and no implicit panic in the core: they hold by construction, through the generator and the core's attributes and lints, which the build checks, not this run.
- `tla-rs`, as checker and as oracle, and rustc are trusted. The conformance gate (`make conformance`) holds `tla-rs` to TLC's recorded results, outside this run.
- That the checks catch bugs other than the control's.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit. `make check-receipts` of ultrastate compares them with the files in the checkout:

- Configuration `MCRaftSessionsCluster.cfg`: `103864c806518ce93f1d6efb5223a004e52aa6e3cfb3b9d2af7358fa6f2d99db`
- Module `MCRaftSessionsCluster.tla`: `82836b3fa5731f21c40d938e500a317a4336b0eddf80ab370f67cdeb983ca0b5`
- Module `RaftSessionsCluster.tla`: `21150f1abcbb6a77b8f7b90e166701d1ba27c6c2e953ef667d52b00f9a8c5659`
- Module `RaftSessions.tla`: `f419b1272a37031cd7376bc673198997af9b9c5ad720f844460af39889199c91`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Core `raft_sessions`: `61622ed141e6b276519816e9d5db626fbca0c82eab94a8303a573bbe31c46f4a`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included. The core counts by the code of its 34 files below their headers: its SHA-256 is that of one line `<sha256>  <path>` for each, in the order of the paths.

## Run

For information: `--verify` does not compare it.

- Check crate: `raft_sessions_check`, 78 files, SHA-256 `a27dbaee9725c2eb0ee1c5b2c2180b1e803a19a93f79557705042b8d298f7949`
- Generator: `ultrastate_codegen 0.1.0 (gen)`: 112 files
- Parser: `tla-rs f1f6c668965d`: 112 files
- Inputs: `sha256 ec6327a5105ffe27e6bf19cc9363081b32611d9a46ec9bf7324d04d2dea62d87`: 112 files
- Obligations: `checked, budget 200000000`: 112 files
- Threads: 16
- alpha: 0.0 s
- obligations: 0.1 s
- obligation_steps: 0.1 s
- control: 1.9 s
- steps: 1.4 s
- tla-rs and edges: 17.1 s
- Total: 20.6 s

Content: 7f530afd7e2c31f0eaec88b0d57ecb792207729576f50a24a2b9fea72ac7d49d
