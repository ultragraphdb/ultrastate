# Receipt of `vsr_log`

Written by `vsr_log_check receipt` from the results of the checks it ran, all of which passed; a run with a failing check writes no receipt. `vsr_log_check receipt --verify` runs the checks again and fails unless everything above the section "Run" is unchanged. The last line holds the SHA-256 of every byte above that line.

## Model

- Configuration: `MCVsrClusterLog.cfg`, root module `MCVsrClusterLog`
- Bounds: N = 3, MaxView = 1, MaxLog = 2, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 0, DiskView = TRUE, Buggy = FALSE
- Invariants: `TypeOK`, `CommitInLog`, `CommittedAgree`, `CommittedKept` and `CommittedSurvives`
- Properties: none

## Claims

Each claim holds within the bounds above.

- **Invariants of the specification.** `TypeOK`, `CommitInLog`, `CommittedAgree`, `CommittedKept` and `CommittedSurvives` hold in every reachable state of the cluster specification. *Model-checked by `tla-rs`* on its 1,381,978 distinct states (5,985,913 generated, depth 30 counting the initial state as 1).
- **Initial states.** α maps the generated cluster's initial states onto the specification's: equal as sets under `tla-rs`'s equality. *Checked through the oracle* on 1 initial state.
- **Successors.** The successors of every reachable state of the generated cluster, through α, equal as a set `tla-rs`'s successors of its α under `Next`, and α's inverse gives the state back from its α. *Compared in `tla-rs`'s own search*, on each state it expands: 5,126,042 successors generated (5,107,172 distinct), 5,985,912 from `tla-rs` (5,107,172 distinct), on all 1,381,978 states, as many as `ultrastate_sweep` explores of the generated cluster (5,126,042 steps, depth 29). For the successors, `tla-rs` computes `Step` once on each of its 27,651 distinct pairs of node and event.
- **α one-to-one.** α maps no two values to one, and α of `init_node(p)` is `InitNode(p)`. *Checked over every value* of each type of at most 2^16 values, each given back by α's inverse: `bool` (2), `Int` (4), `Set` (8), `Status` (3), `IntSeq2` (7), `LocalEvent` (6), `Message` (1,539), `Event` (1,545), `Commitment` (4), `CommitmentSeq2` (21), `[Int; 3]` (27); and on the 3 nodes. *Checked on the reachable states*: α's inverse gives each of the 1,381,978 reachable states back from its α (*Successors*), so no two share an α; and by *Initial states* and *Successors* α maps them onto the 1,381,978 distinct states of `tla-rs`, as many.
- **Bisimulation.** α is a one-to-one map of the generated cluster's reachable states onto the specification's that maps the initial states to the initial states and the successors of each state to those of its image: a bisimulation of the two reachable state graphs. *Follows from* *Initial states*, *Successors* and *α one-to-one*.
- **Claims of the generated cluster.** Through α, `TypeOK`, `CommitInLog`, `CommittedAgree`, `CommittedKept` and `CommittedSurvives` hold in every reachable state of the generated cluster. *Follows from* the claims of the specification and *Bisimulation*. The exploration also checks `CommitInLog`, `CommittedAgree`, `CommittedKept` and `CommittedSurvives` on the generated cluster itself, as the core translates it: none violated.
- **Step agreement on the reachable pairs.** The generated `step` and `Step` agree, through α on the next state and the outbox, on every distinct pair of node and event the exploration applies. *Explored by `ultrastate_sweep`* and *compared by `tla-rs`*: 27,651 pairs applied, 27,651 checked.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit, each decoded by α's inverse and given back by α. *Checked through `tla-rs`*: 16,349,836 pairs, 4,485,702 of the arms' joint checks, 4,485,702 of these again with the unread fields at other values, 6,858,432 representing abstracted calls, 520,000 of the read-set checks.
- **Step agreement on every pair.** The generated `step` and `Step` agree on every node of `Node`, reachable or not, and every event of `Event`. *Follows from* *Step agreement on the obligations' pairs*, which hold every value of the fields an arm reads, and from two analyses: `ultrastate_tla` finds the fields each arm of `Step` reads, and `ultrastate_reads` finds in the core's source that each of the 13 arms of `step` reads no other. An arm whose calls the obligations abstract is compared on every value of the fields it reads: 13,716,864 pairs. `docs/PROOF_TRANSFER.md` of ultrastate gives the argument.
- **Obligations.** Every arm of `Step` evaluates, keeps the node in `Node`, and sends at most the outbox's capacity of messages, each in `Message`, on every type-admitted node and every event of its tag. *Checked by `ultrastate_tla`'s obligations* with their default settings and a budget of 200,000,000 evaluations a check, arm by arm:
  - `ClientRequest`: 756 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Prepare`: 27,216 pairs jointly; its read set confirmed on 20,000 random nodes
  - `PrepareOk`: 367,416 pairs jointly; its read set confirmed on 20,000 random nodes
  - `SendCommit`: 378 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Commit`: 6,804 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Timeout`: 18 pairs jointly; its read set confirmed on 20,000 random nodes
  - `StartViewChange`: 2,592 pairs jointly; its read set confirmed on 20,000 random nodes
  - `SendDoViewChange`: 6,048 pairs jointly; its read set confirmed on 20,000 random nodes
  - `DoViewChange`: its calls of `Active` abstracted by their result sets; its read set confirmed on 20,000 random nodes
  - `StartView`: 6,804 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Crash`: 12 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Recovery`: 3,402 pairs jointly; its read set confirmed on 20,000 random nodes
  - `RecoveryResponse`: 4,064,256 pairs jointly; its read set confirmed on 20,000 random nodes

## Disagreements

None. `tla-rs` found no invariant or property violated, α no failure, and the obligations none; `step` and `Step` agree on all 27,651 reachable pairs and all 16,349,836 pairs the obligations admit; the initial states agree, and so do the successors of all 1,381,978 reachable states.

## Not claimed

- Anything outside the bounds: the model's constants at other values.
- Liveness: no property of the model has a temporal part beyond its state predicates and actions.
- Freedom from deadlock: the model does not check it.
- A proof: this run checks no TLAPS proof.
- α one-to-one on values no reachable state holds of the types not enumerated: `Node` (more than 2^16 values), `MessageSeq2` (more than 2^16 values), `NodeOut` (more than 2^16 values), `MessageSet` (more than 2^16 values), `VsrCluster` (more than 2^16 values), `[Node; 3]` (more than 2^16 values).
- The analyses of the fields each arm reads, of the specification in `ultrastate_tla` and of the core's source in `ultrastate_reads`, are trusted: *Step agreement on every pair* rests on them. The read-set checks test both on random nodes.
- Fingerprints are assumed not to collide on both sides at once: the exploration tells states apart by a 64-bit fingerprint, and `tla-rs` by TLC's. A collision on one side drops a reachable state there, which the equal counts of 1,381,978 states on each side rule out.
- No `unsafe`, no allocation, no overflow and no implicit panic in the core: they hold by construction, through the generator and the core's attributes and lints, which the build checks, not this run.
- `tla-rs`, as checker and as oracle, and rustc are trusted. The conformance gate (`make conformance`) holds `tla-rs` to TLC's recorded results, outside this run.
- That the checks catch a bug: no control was run.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit. `make check-receipts` of ultrastate compares them with the files in the checkout:

- Configuration `MCVsrClusterLog.cfg`: `fa9d7966f7c3d14a0dee8094b301740d8e22a4d847958b3f5fe3b23e099f4271`
- Module `MCVsrClusterLog.tla`: `92d0bfc706035ba5bc5f21057789b2e12cc49dabab42074d5dfff72abb9258bb`
- Module `MCVsrCluster.tla`: `196ecee0a367cbd082c910641cbdf09153414b2b41a6151e9d2489beafd2502c`
- Module `VsrCluster.tla`: `0e5b3cb5c74561767d5437f0672fc659d340b74157fa7c8b3d95604fb5f38bd4`
- Module `VsrReplica.tla`: `5422806085cb1a9a6a1178f14822fb5f384851d83dc928e1c8d18e3b4fe95e76`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Core `vsr_log`: `dccd5e4056bcda0c1384439815b9dd9265f2e8ae76b6776c46b13949798d3fc4`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included. The core counts by the code of its 46 files below their headers: its SHA-256 is that of one line `<sha256>  <path>` for each, in the order of the paths.

## Run

For information: `--verify` does not compare it.

- Check crate: `vsr_log_check`, 82 files, SHA-256 `4db2d55cca29e323e594d5452d69cd0a4b7cda66d500e5a763833e3b6557722a`
- Generator: `ultrastate_codegen 0.1.0 (gen)`: 128 files
- Parser: `tla-rs f1f6c668965d`: 128 files
- Inputs: `sha256 7ad7e87cb374590f04cdf46484e72bce9041626e2bc95c4bd72a22fdf4b2513d`: 128 files
- Obligations: `checked, budget 200000000`: 128 files
- Threads: 16
- alpha: 0.0 s
- obligations: 13.0 s
- obligation_steps: 73.5 s
- steps: 4.3 s
- tla-rs and edges: 42.3 s
- Total: 133.1 s

Content: 00c0145577be9f25d69aed1ef030547f88277afcccdf8afbab181c8bbda600be
