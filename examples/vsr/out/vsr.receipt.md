# Receipt of `vsr`

Written by `vsr_check receipt` from the results of the checks it ran, all of which passed; a run with a failing check writes no receipt. `vsr_check receipt --verify` runs the checks again and fails unless everything above the section "Run" is unchanged. The last line holds the SHA-256 of every byte above that line.

## Model

- Configuration: `MCVsrCluster.cfg`, root module `MCVsrCluster`
- Bounds: N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = FALSE
- Invariants: `TypeOK`, `CommitInLog`, `CommittedAgree`, `CommittedKept` and `CommittedSurvives`
- Properties: none

## Claims

Each claim holds within the bounds above.

- **Invariants of the specification.** `TypeOK`, `CommitInLog`, `CommittedAgree`, `CommittedKept` and `CommittedSurvives` hold in every reachable state of the cluster specification. *Model-checked by `tla-rs`* on its 18,182,118 distinct states (71,143,410 generated, depth 41 counting the initial state as 1).
- **Initial states.** α maps the generated cluster's initial states onto the specification's: equal as sets under `tla-rs`'s equality. *Checked through the oracle* on 1 initial state.
- **Successors.** The successors of every reachable state of the generated cluster, through α, equal as a set `tla-rs`'s successors of its α under `Next`, and α's inverse gives the state back from its α. *Compared in `tla-rs`'s own search*, on each state it expands: 63,833,573 successors generated (63,709,069 distinct), 71,143,409 from `tla-rs` (63,709,069 distinct), on all 18,182,118 states, as many as `ultrastate_sweep` explores of the generated cluster (63,833,573 steps, depth 40). For the successors, `tla-rs` computes `Step` once on each of its 10,150 distinct pairs of node and event.
- **α one-to-one.** α maps no two values to one, and α of `init_node(p)` is `InitNode(p)`. *Checked over every value* of each type of at most 2^16 values, each given back by α's inverse: `bool` (2), `Int` (4), `Set` (8), `Status` (3), `IntSeq1` (3), `LocalEvent` (6), `Message` (495), `Event` (501), `Commitment` (4), `CommitmentSeq1` (5), `[Int; 3]` (8); and on the 3 nodes. *Checked on the reachable states*: α's inverse gives each of the 18,182,118 reachable states back from its α (*Successors*), so no two share an α; and by *Initial states* and *Successors* α maps them onto the 18,182,118 distinct states of `tla-rs`, as many.
- **Bisimulation.** α is a one-to-one map of the generated cluster's reachable states onto the specification's that maps the initial states to the initial states and the successors of each state to those of its image: a bisimulation of the two reachable state graphs. *Follows from* *Initial states*, *Successors* and *α one-to-one*.
- **Claims of the generated cluster.** Through α, `TypeOK`, `CommitInLog`, `CommittedAgree`, `CommittedKept` and `CommittedSurvives` hold in every reachable state of the generated cluster. *Follows from* the claims of the specification and *Bisimulation*. The exploration also checks `CommitInLog`, `CommittedAgree`, `CommittedKept` and `CommittedSurvives` on the generated cluster itself, as the core translates it: none violated.
- **Step agreement on the reachable pairs.** The generated `step` and `Step` agree, through α on the next state and the outbox, on every distinct pair of node and event the exploration applies. *Explored by `ultrastate_sweep`* and *compared by `tla-rs`*: 10,150 pairs applied, 10,150 checked.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit, each decoded by α's inverse and given back by α. *Checked through `tla-rs`*: 2,532,316 pairs, 1,006,158 of the arms' joint checks, 1,006,158 of these again with the unread fields at other values, 0 representing abstracted calls, 520,000 of the read-set checks.
- **Step agreement on every pair.** The generated `step` and `Step` agree on every node of `Node`, reachable or not, and every event of `Event`. *Follows from* *Step agreement on the obligations' pairs*, which hold every value of the fields an arm reads, and from two analyses: `ultrastate_tla` finds the fields each arm of `Step` reads, and `ultrastate_reads` finds in the core's source that each of the 13 arms of `step` reads no other. `docs/PROOF_TRANSFER.md` of ultrastate gives the argument.
- **Obligations.** Every arm of `Step` evaluates, keeps the node in `Node`, and sends at most the outbox's capacity of messages, each in `Message`, on every type-admitted node and every event of its tag. *Checked by `ultrastate_tla`'s obligations* with their default settings and a budget of 200,000,000 evaluations a check, arm by arm:
  - `ClientRequest`: 216 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Prepare`: 2,592 pairs jointly; its read set confirmed on 20,000 random nodes
  - `PrepareOk`: 15,552 pairs jointly; its read set confirmed on 20,000 random nodes
  - `SendCommit`: 108 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Commit`: 1,296 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Timeout`: 18 pairs jointly; its read set confirmed on 20,000 random nodes
  - `StartViewChange`: 2,592 pairs jointly; its read set confirmed on 20,000 random nodes
  - `SendDoViewChange`: 1,728 pairs jointly; its read set confirmed on 20,000 random nodes
  - `DoViewChange`: 559,872 pairs jointly; its read set confirmed on 20,000 random nodes
  - `StartView`: 1,296 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Crash`: 12 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Recovery`: 972 pairs jointly; its read set confirmed on 20,000 random nodes
  - `RecoveryResponse`: 419,904 pairs jointly; its read set confirmed on 20,000 random nodes
- **The checks catch a deliberate bug.** The control `vsr_bug_check`, generated from the model N = 3, MaxView = 1, MaxLog = 1, MaxOp = 1, MaxNonce = 1, FirstFaulty = 1, LastFaulty = 2, DiskView = TRUE, Buggy = TRUE, fails both checks held to this model: step agreement ("step and Step disagree") and the successor sets ("the successors of VsrCluster { nodes: [Node { me: 0, nonce: 0, view: 0, status: Normal, log: IntSeq1…"); held to its own model, both pass, step agreement at the bound of 20000 states and the successor sets at the bound of 20000 states. *Run* on one thread, each check bounded at 20,000 states.

## Disagreements

None. `tla-rs` found no invariant or property violated, α no failure, and the obligations none; `step` and `Step` agree on all 10,150 reachable pairs and all 2,532,316 pairs the obligations admit; the initial states agree, and so do the successors of all 18,182,118 reachable states.

## Not claimed

- Anything outside the bounds: the model's constants at other values.
- Liveness: no property of the model has a temporal part beyond its state predicates and actions.
- Freedom from deadlock: the model does not check it.
- A proof: this run checks no TLAPS proof.
- α one-to-one on values no reachable state holds of the types not enumerated: `Node` (more than 2^16 values), `MessageSeq2` (more than 2^16 values), `NodeOut` (more than 2^16 values), `MessageSet` (more than 2^16 values), `VsrCluster` (more than 2^16 values), `[Node; 3]` (more than 2^16 values).
- The analyses of the fields each arm reads, of the specification in `ultrastate_tla` and of the core's source in `ultrastate_reads`, are trusted: *Step agreement on every pair* rests on them. The read-set checks test both on random nodes.
- Fingerprints are assumed not to collide on both sides at once: the exploration tells states apart by a 64-bit fingerprint, and `tla-rs` by TLC's. A collision on one side drops a reachable state there, which the equal counts of 18,182,118 states on each side rule out.
- No `unsafe`, no allocation, no overflow and no implicit panic in the core: they hold by construction, through the generator and the core's attributes and lints, which the build checks, not this run.
- `tla-rs`, as checker and as oracle, and rustc are trusted. The conformance gate (`make conformance`) holds `tla-rs` to TLC's recorded results, outside this run.
- That the checks catch bugs other than the control's.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit. `make check-receipts` of ultrastate compares them with the files in the checkout:

- Configuration `MCVsrCluster.cfg`: `305b8aeda341eef4c465e59f71fe73781be6aa7602075460bffaa3ad7014a7f5`
- Module `MCVsrCluster.tla`: `196ecee0a367cbd082c910641cbdf09153414b2b41a6151e9d2489beafd2502c`
- Module `VsrCluster.tla`: `0e5b3cb5c74561767d5437f0672fc659d340b74157fa7c8b3d95604fb5f38bd4`
- Module `VsrReplica.tla`: `5422806085cb1a9a6a1178f14822fb5f384851d83dc928e1c8d18e3b4fe95e76`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Core `vsr`: `7ceca71c88bfda54f268dfe4b28116d5cee87e597ca445b65342988277e7bea3`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included. The core counts by the code of its 46 files below their headers: its SHA-256 is that of one line `<sha256>  <path>` for each, in the order of the paths.

## Run

For information: `--verify` does not compare it.

- Check crate: `vsr_check`, 82 files, SHA-256 `20423fe2561ef23b9a86f609b364c58e51b90f7dcc6536ebf116d27ce03a8a59`
- Generator: `ultrastate_codegen 0.1.0 (gen)`: 128 files
- Parser: `tla-rs f1f6c668965d`: 128 files
- Inputs: `sha256 311067204a8aed76251c035c9838c19b00fff0f2b3309c3bf8cc52eb8bf25088`: 128 files
- Obligations: `checked, budget 200000000`: 128 files
- Threads: 16
- alpha: 0.0 s
- obligations: 1.1 s
- obligation_steps: 1.4 s
- control: 6.1 s
- steps: 63.3 s
- tla-rs and edges: 553.1 s
- Total: 625.0 s

Content: e25c73742c043d647bcc1385dd34d94df4a66d0f0e8c839d2c4af7ffe6b4a625
