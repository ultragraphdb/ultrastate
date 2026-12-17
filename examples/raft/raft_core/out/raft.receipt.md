# Receipt of `raft`

Written by `raft_check receipt` from the results of the checks it ran, all of which passed; a run with a failing check writes no receipt. `raft_check receipt --verify` runs the checks again and fails unless everything above the section "Run" is unchanged. The last line holds the SHA-256 of every byte above that line.

## Model

- Configuration: `MCRaftCluster.cfg`, root module `MCRaftCluster`
- Bounds: N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = FALSE
- Invariants: `TypeOK`, `ElectionSafety`, `LogMatching`, `LeaderCompleteness`, `AppliedCommitted` and `StateMachineSafety`
- Properties: `LeaderAppendOnly`

## Claims

Each claim holds within the bounds above.

- **Invariants of the specification.** `TypeOK`, `ElectionSafety`, `LogMatching`, `LeaderCompleteness`, `AppliedCommitted` and `StateMachineSafety` hold in every reachable state of the cluster specification. *Model-checked by `tla-rs`* on its 403,101 distinct states (3,828,559 generated, depth 25 counting the initial state as 1).
- **`LeaderAppendOnly` of the specification.** Every behaviour of the cluster specification satisfies `LeaderAppendOnly`. *Model-checked by `tla-rs`* on the same states: its action `[A]_v` holds of every step.
- **Initial states.** α maps the generated cluster's initial states onto the specification's: equal as sets under `tla-rs`'s equality. *Checked through the oracle* on 1 initial state.
- **Successors.** The successors of every reachable state of the generated cluster, through α, equal as a set `tla-rs`'s successors of its α under `Next`, and α's inverse gives the state back from its α. *Compared in `tla-rs`'s own search*, on each state it expands: 3,310,119 successors generated (2,832,444 distinct), 3,828,558 from `tla-rs` (2,832,444 distinct), on all 403,101 states, as many as `ultrastate_sweep` explores of the generated cluster (3,310,119 steps, depth 24). For the successors, `tla-rs` computes `Step` once on each of its 2,826 distinct pairs of node and event.
- **α one-to-one.** α maps no two values to one, and α of `init_node(p)` is `InitNode(p)`. *Checked over every value* of each type of at most 2^16 values, each given back by α's inverse: `bool` (2), `Int` (5), `Set` (8), `Entry` (2), `EntrySeq2` (7), `Role` (3), `LocalEvent` (3), `EntrySeq1` (3), `Message` (1,224), `Event` (1,227), `TermServerSet` (64), `TermIndexTermValueSet` (4,096), `IndexTermTermValueSet` (4,096), `IndexTermValueSet` (64), `[Int; 3]` (27), `[Int; 3]` (27); and on the 3 nodes. *Checked on the reachable states*: α's inverse gives each of the 403,101 reachable states back from its α (*Successors*), so no two share an α; and by *Initial states* and *Successors* α maps them onto the 403,101 distinct states of `tla-rs`, as many.
- **Bisimulation.** α is a one-to-one map of the generated cluster's reachable states onto the specification's that maps the initial states to the initial states and the successors of each state to those of its image: a bisimulation of the two reachable state graphs. *Follows from* *Initial states*, *Successors* and *α one-to-one*.
- **Claims of the generated cluster.** Through α, `TypeOK`, `ElectionSafety`, `LogMatching`, `LeaderCompleteness`, `AppliedCommitted` and `StateMachineSafety` hold in every reachable state of the generated cluster, and each of its behaviours satisfies `LeaderAppendOnly`. *Follows from* the claims of the specification and *Bisimulation*. The exploration also checks `ElectionSafety`, `LogMatching`, `LeaderCompleteness`, `AppliedCommitted` and `StateMachineSafety` on the generated cluster itself, as the core translates it: none violated.
- **Step agreement on the reachable pairs.** The generated `step` and `Step` agree, through α on the next state and the outbox, on every distinct pair of node and event the exploration applies. *Explored by `ultrastate_sweep`* and *compared by `tla-rs`*: 2,826 pairs applied, 2,826 checked.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit, each decoded by α's inverse and given back by α. *Checked through `tla-rs`*: 67,004,310 pairs, 33,362,155 of the arms' joint checks, 33,362,155 of these again with the unread fields at other values, 0 representing abstracted calls, 280,000 of the read-set checks.
- **Step agreement on every pair.** The generated `step` and `Step` agree on every node of `Node`, reachable or not, and every event of `Event`. *Follows from* *Step agreement on the obligations' pairs*, which hold every value of the fields an arm reads, and from two analyses: `ultrastate_tla` finds the fields each arm of `Step` reads, and `ultrastate_reads` finds in the core's source that each of the 7 arms of `step` reads no other. `docs/PROOF_TRANSFER.md` of ultrastate gives the argument.
- **Obligations.** Every arm of `Step` evaluates, keeps the node in `Node`, and sends at most the outbox's capacity of messages, each in `Message`, on every type-admitted node and every event of its tag. *Checked by `ultrastate_tla`'s obligations* with their default settings and a budget of 200,000,000 evaluations a check, arm by arm:
  - `Timeout`: 1,008 pairs jointly; its read set confirmed on 20,000 random nodes
  - `RequestVote`: 18,144 pairs jointly; its read set confirmed on 20,000 random nodes
  - `RequestVoteResponse`: 2,939,328 pairs jointly; its read set confirmed on 20,000 random nodes
  - `ClientRequest`: 275,562 pairs jointly; its read set confirmed on 20,000 random nodes
  - `AppendEntries`: 367,416 pairs jointly; its read set confirmed on 20,000 random nodes
  - `AppendEntriesResponse`: 29,760,696 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Restart`: 1 pairs jointly; its read set confirmed on 20,000 random nodes
- **The checks catch a deliberate bug.** The control `raft_bug_check`, generated from the model N = 3, MaxTerm = 1, MaxLog = 2, MaxValue = 0, Buggy = TRUE, fails both checks held to this model: step agreement ("step and Step disagree") and the successor sets ("the successors of RaftCluster { nodes: [Node { me: 0, current_term: 1, voted_for: 0, log: EntrySeq2 …"); held to its own model, both pass, step agreement at the bound of 20000 states and the successor sets at the bound of 20000 states. *Run* on one thread, each check bounded at 20,000 states.

## Disagreements

None. `tla-rs` found no invariant or property violated, α no failure, and the obligations none; `step` and `Step` agree on all 2,826 reachable pairs and all 67,004,310 pairs the obligations admit; the initial states agree, and so do the successors of all 403,101 reachable states.

## Not claimed

- Anything outside the bounds: the model's constants at other values.
- Liveness: no property of the model has a temporal part beyond its state predicates and actions.
- Freedom from deadlock: the model does not check it.
- A proof: this run checks no TLAPS proof.
- α one-to-one on values no reachable state holds of the types not enumerated: `Node` (more than 2^16 values), `MessageSeq2` (more than 2^16 values), `NodeOut` (more than 2^16 values), `MessageSet` (more than 2^16 values), `RaftCluster` (more than 2^16 values), `[Node; 3]` (more than 2^16 values).
- The analyses of the fields each arm reads, of the specification in `ultrastate_tla` and of the core's source in `ultrastate_reads`, are trusted: *Step agreement on every pair* rests on them. The read-set checks test both on random nodes.
- Fingerprints are assumed not to collide on both sides at once: the exploration tells states apart by a 64-bit fingerprint, and `tla-rs` by TLC's. A collision on one side drops a reachable state there, which the equal counts of 403,101 states on each side rule out.
- No `unsafe`, no allocation, no overflow and no implicit panic in the core: they hold by construction, through the generator and the core's attributes and lints, which the build checks, not this run.
- `tla-rs`, as checker and as oracle, and rustc are trusted. The conformance gate (`make conformance`) holds `tla-rs` to TLC's recorded results, outside this run.
- That the checks catch bugs other than the control's.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit. `make check-receipts` of ultrastate compares them with the files in the checkout:

- Configuration `MCRaftCluster.cfg`: `cc6f1b3166f913d7692df870123945e5f55535d3c03b220719d1ef4d88920774`
- Module `MCRaftCluster.tla`: `a33866cdbce6bc27a4d65de2f3f67e252ed6e7ab074eb8081d99e899ec0fa41f`
- Module `RaftCluster.tla`: `ded8866c1bf07af0f20158b01d8c0e1cdd4d630eee84de6e935f88141881e3a4`
- Module `RaftServer.tla`: `6982af0d53a4cdedc440cdb464a46664eb018e6ca9d4445eeb19e0bc199cec36`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Core `raft`: `0dac4886daac55abf14a1f45d85be403906a9be9cf26f4cbac745ef40e2abaae`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included. The core counts by the code of its 44 files below their headers: its SHA-256 is that of one line `<sha256>  <path>` for each, in the order of the paths.

## Run

For information: `--verify` does not compare it.

- Check crate: `raft_check`, 94 files, SHA-256 `c0b0321b46c5d66ce9731f01e271010bc434e081e2eb29a28171e720af87eb1d`
- Generator: `ultrastate_codegen 0.1.0 (gen)`: 138 files
- Parser: `tla-rs f1f6c668965d`: 138 files
- Inputs: `sha256 f0fb82a68d2ee5c7946a15b5b8c87497a6c7cd092f443f5d2d380f1fc6a03b10`: 138 files
- Obligations: `checked, budget 200000000`: 138 files
- Threads: 16
- alpha: 0.0 s
- obligations: 19.9 s
- obligation_steps: 29.7 s
- control: 13.9 s
- steps: 0.9 s
- tla-rs and edges: 28.3 s
- Total: 92.8 s

Content: 26d3abd66c7ce94328b39658c561f1b20a0ac38206b0a74f0cea36a80e6e9675
