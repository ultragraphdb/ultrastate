# Receipt of `raft_reads`

Written by `raft_reads_check receipt` from the results of the checks it ran, all of which passed; a run with a failing check writes no receipt. `raft_reads_check receipt --verify` runs the checks again and fails unless everything above the section "Run" is unchanged. The last line holds the SHA-256 of every byte above that line.

## Model

- Configuration: `MCRaftReadsCluster.cfg`, root module `MCRaftReadsCluster`
- Bounds: N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = FALSE
- Invariants: `TypeOK`, `MajorityWasStillThere` and `EndsWithItsTerm`
- Properties: none

## Claims

Each claim holds within the bounds above.

- **Invariants of the specification.** `TypeOK`, `MajorityWasStillThere` and `EndsWithItsTerm` hold in every reachable state of the cluster specification. *Model-checked by `tla-rs`* on its 79,507 distinct states (1,115,464 generated, depth 25 counting the initial state as 1).
- **Initial states.** α maps the generated cluster's initial states onto the specification's: equal as sets under `tla-rs`'s equality. *Checked through the oracle* on 1 initial state.
- **Successors.** The successors of every reachable state of the generated cluster, through α, equal as a set `tla-rs`'s successors of its α under `Next`, and α's inverse gives the state back from its α. *Compared in `tla-rs`'s own search*, on each state it expands: 1,109,916 successors generated (915,771 distinct), 1,115,463 from `tla-rs` (915,771 distinct), on all 79,507 states, as many as `ultrastate_sweep` explores of the generated cluster (1,109,916 steps, depth 24). For the successors, `tla-rs` computes `Step` once on each of its 210 distinct pairs of node and event.
- **α one-to-one.** α maps no two values to one, and α of `init_node(p)` is `InitNode(p)`. *Checked over every value* of each type of at most 2^16 values, each given back by α's inverse: `bool` (2), `Int` (3), `Set` (8), `Node` (768), `LocalEvent` (6), `Message` (72), `Event` (78), `MessageSeq2` (5,257), `ServerTermReadSet` (4,096); and on the 3 nodes. *Checked on the reachable states*: α's inverse gives each of the 79,507 reachable states back from its α (*Successors*), so no two share an α; and by *Initial states* and *Successors* α maps them onto the 79,507 distinct states of `tla-rs`, as many.
- **Bisimulation.** α is a one-to-one map of the generated cluster's reachable states onto the specification's that maps the initial states to the initial states and the successors of each state to those of its image: a bisimulation of the two reachable state graphs. *Follows from* *Initial states*, *Successors* and *α one-to-one*.
- **Claims of the generated cluster.** Through α, `TypeOK`, `MajorityWasStillThere` and `EndsWithItsTerm` hold in every reachable state of the generated cluster. *Follows from* the claims of the specification and *Bisimulation*. The exploration also checks `MajorityWasStillThere` and `EndsWithItsTerm` on the generated cluster itself, as the core translates it: none violated.
- **Step agreement on the reachable pairs.** The generated `step` and `Step` agree, through α on the next state and the outbox, on every distinct pair of node and event the exploration applies. *Explored by `ultrastate_sweep`* and *compared by `tla-rs`*: 210 pairs applied, 210 checked.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit, each decoded by α's inverse and given back by α. *Checked through `tla-rs`*: 205,830 pairs, 2,915 of the arms' joint checks, 2,915 of these again with the unread fields at other values, 0 representing abstracted calls, 200,000 of the read-set checks.
- **Step agreement on every pair.** The generated `step` and `Step` agree on every node of `Node`, reachable or not, and every event of `Event`. *Follows from* *Step agreement on the obligations' pairs*, which hold every value of the fields an arm reads, and from two analyses: `ultrastate_tla` finds the fields each arm of `Step` reads, and `ultrastate_reads` finds in the core's source that each of the 5 arms of `step` reads no other. `docs/PROOF_TRANSFER.md` of ultrastate gives the argument.
- **Obligations.** Every arm of `Step` evaluates, keeps the node in `Node`, and sends at most the outbox's capacity of messages, each in `Message`, on every type-admitted node and every event of its tag. *Checked by `ultrastate_tla`'s obligations* with their default settings and a budget of 200,000,000 evaluations a check, arm by arm:
  - `Raft`: 8 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Ask`: 384 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Check`: 216 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Answer`: 2,304 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Restart`: 3 pairs jointly; its read set confirmed on 20,000 random nodes
- **The checks catch a deliberate bug.** The control `raft_reads_bug_check`, generated from the model N = 3, MaxTerm = 1, MaxIndex = 1, MaxRead = 1, Buggy = TRUE, fails both checks held to this model: step agreement ("step and Step disagree") and the successor sets ("the successors of RaftReadsCluster { nodes: [Node { me: 0, term: 1, ready: 1, sent: 0, done: 0, inde…"); held to its own model, both pass, step agreement complete and the successor sets complete. *Run* on one thread, each check bounded at 20,000 states.

## Disagreements

None. `tla-rs` found no invariant or property violated, α no failure, and the obligations none; `step` and `Step` agree on all 210 reachable pairs and all 205,830 pairs the obligations admit; the initial states agree, and so do the successors of all 79,507 reachable states.

## Not claimed

- Anything outside the bounds: the model's constants at other values.
- Liveness: no property of the model has a temporal part beyond its state predicates and actions.
- Freedom from deadlock: the model does not check it.
- A proof: this run checks no TLAPS proof.
- α one-to-one on values no reachable state holds of the types not enumerated: `NodeOut` (more than 2^16 values), `MessageSet` (more than 2^16 values), `ServerTermReadServerSet` (more than 2^16 values), `RaftReadsCluster` (more than 2^16 values), `[Node; 3]` (more than 2^16 values).
- The analyses of the fields each arm reads, of the specification in `ultrastate_tla` and of the core's source in `ultrastate_reads`, are trusted: *Step agreement on every pair* rests on them. The read-set checks test both on random nodes.
- Fingerprints are assumed not to collide on both sides at once: the exploration tells states apart by a 64-bit fingerprint, and `tla-rs` by TLC's. A collision on one side drops a reachable state there, which the equal counts of 79,507 states on each side rule out.
- No `unsafe`, no allocation, no overflow and no implicit panic in the core: they hold by construction, through the generator and the core's attributes and lints, which the build checks, not this run.
- `tla-rs`, as checker and as oracle, and rustc are trusted. The conformance gate (`make conformance`) holds `tla-rs` to TLC's recorded results, outside this run.
- That the checks catch bugs other than the control's.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit. `make check-receipts` of ultrastate compares them with the files in the checkout:

- Configuration `MCRaftReadsCluster.cfg`: `aff8cd4e40b04275f1ec9e7041828b457804b7136ffab63d34b98a575fe63335`
- Module `MCRaftReadsCluster.tla`: `64464c4a2c1559b3c6ceadfffbb9330ce34f1191cda706cdd3140ad6e0ad5637`
- Module `RaftReadsCluster.tla`: `7d899b4d6bdf5a42a7f9c2bc2695c2183e149bd7eafc0cf085173c0d8b495e0e`
- Module `RaftReads.tla`: `5d80ceea855c902ceeb889dc1b94f85776eacd85604b9bb66550175b48154506`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Core `raft_reads`: `d0667ce1c766bd70d477a4d4f7bac216dc37e5cd770a98874458780115517a47`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included. The core counts by the code of its 36 files below their headers: its SHA-256 is that of one line `<sha256>  <path>` for each, in the order of the paths.

## Run

For information: `--verify` does not compare it.

- Check crate: `raft_reads_check`, 79 files, SHA-256 `5b90e85813b14f6c5bc1db61a2c249b24f5e4bcca8c6daf11931c8bebaf6942f`
- Generator: `ultrastate_codegen 0.1.0 (gen)`: 115 files
- Parser: `tla-rs f1f6c668965d`: 115 files
- Inputs: `sha256 0c0c8a52ed276646feb6bd74767ec711042f830b08e01d349dd0f69eae87b1f8`: 115 files
- Obligations: `checked, budget 200000000`: 115 files
- Threads: 16
- alpha: 0.0 s
- obligations: 0.1 s
- obligation_steps: 0.2 s
- control: 4.0 s
- steps: 0.2 s
- tla-rs and edges: 2.7 s
- Total: 7.2 s

Content: 1739e8e575a96d175072e6cea4082f0ca0c0c71611dc8afe82e34aba872e6b15
