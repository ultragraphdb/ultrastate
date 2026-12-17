# Receipt of `election`

Written by `election_check receipt` from the results of the checks it ran, all of which passed; a run with a failing check writes no receipt. `election_check receipt --verify` runs the checks again and fails unless everything above the section "Run" is unchanged. The last line holds the SHA-256 of every byte above that line.

## Model

- Configuration: `MCElectionCluster.cfg`, root module `MCElectionCluster`
- Bounds: N = 3, Buggy = FALSE
- Invariants: `TypeOK` and `OneLeader`
- Properties: none

## Claims

Each claim holds within the bounds above.

- **Invariants of the specification.** `TypeOK` and `OneLeader` hold in every reachable state of the cluster specification. *Model-checked by `tla-rs`* on its 16,415 distinct states (175,582 generated, depth 16 counting the initial state as 1).
- **Initial states.** α maps the generated cluster's initial states onto the specification's: equal as sets under `tla-rs`'s equality. *Checked through the oracle* on 1 initial state.
- **Successors.** The successors of every reachable state of the generated cluster, through α, equal as a set `tla-rs`'s successors of its α under `Next`, and α's inverse gives the state back from its α. *Compared in `tla-rs`'s own search*, on each state it expands: 144,168 successors generated (118,623 distinct), 175,581 from `tla-rs` (118,623 distinct), on all 16,415 states, as many as `ultrastate_sweep` explores of the generated cluster (144,168 steps, depth 15). For the successors, `tla-rs` computes `Step` once on each of its 417 distinct pairs of node and event.
- **α one-to-one.** α maps no two values to one, and α of `init_node(p)` is `InitNode(p)`. *Checked over every value* of each type of at most 2^16 values, each given back by α's inverse: `bool` (2), `Int` (4), `Set` (8), `Node` (192), `LocalEvent` (5), `Message` (18), `Event` (23), `NodeOut` (3,648), `Option<Message>` (19); and on the 3 nodes. *Checked on the reachable states*: α's inverse gives each of the 16,415 reachable states back from its α (*Successors*), so no two share an α; and by *Initial states* and *Successors* α maps them onto the 16,415 distinct states of `tla-rs`, as many.
- **Bisimulation.** α is a one-to-one map of the generated cluster's reachable states onto the specification's that maps the initial states to the initial states and the successors of each state to those of its image: a bisimulation of the two reachable state graphs. *Follows from* *Initial states*, *Successors* and *α one-to-one*.
- **Claims of the generated cluster.** Through α, `TypeOK` and `OneLeader` hold in every reachable state of the generated cluster. *Follows from* the claims of the specification and *Bisimulation*. The exploration also checks `OneLeader` on the generated cluster itself, as the core translates it: none violated.
- **Step agreement on the reachable pairs.** The generated `step` and `Step` agree, through α on the next state and the outbox, on every distinct pair of node and event the exploration applies. *Explored by `ultrastate_sweep`* and *compared by `tla-rs`*: 417 pairs applied, 417 checked.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit, each decoded by α's inverse and given back by α. *Checked through `tla-rs`*: 200,960 pairs, 480 of the arms' joint checks, 480 of these again with the unread fields at other values, 0 representing abstracted calls, 200,000 of the read-set checks.
- **Step agreement on every pair.** The generated `step` and `Step` agree on every node of `Node`, reachable or not, and every event of `Event`. *Follows from* *Step agreement on the obligations' pairs*, which hold every value of the fields an arm reads, and from two analyses: `ultrastate_tla` finds the fields each arm of `Step` reads, and `ultrastate_reads` finds in the core's source that each of the 5 arms of `step` reads no other. `docs/PROOF_TRANSFER.md` of ultrastate gives the argument.
- **Obligations.** Every arm of `Step` evaluates, keeps the node in `Node`, and sends at most the outbox's capacity of messages, each in `Message`, on every type-admitted node and every event of its tag. *Checked by `ultrastate_tla`'s obligations* with their default settings and a budget of 200,000,000 evaluations a check, arm by arm:
  - `Campaign`: 288 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Ask`: 108 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Grant`: 72 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Win`: 8 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Crash`: 4 pairs jointly; its read set confirmed on 20,000 random nodes
- **The checks catch a deliberate bug.** The control `election_bug_check`, generated from the model N = 3, Buggy = TRUE, fails both checks held to this model: step agreement ("step and Step disagree") and the successor sets ("the successors of ElectionCluster { nodes: [Node { me: 0, vote: 0, backers: 1, leader: false }, Node…"); held to its own model, both pass, step agreement at the bound of 20000 states and the successor sets at the bound of 20000 states. *Run* on one thread, each check bounded at 20,000 states.

## Disagreements

None. `tla-rs` found no invariant or property violated, α no failure, and the obligations none; `step` and `Step` agree on all 417 reachable pairs and all 200,960 pairs the obligations admit; the initial states agree, and so do the successors of all 16,415 reachable states.

## Not claimed

- Anything outside the bounds: the model's constants at other values.
- Liveness: no property of the model has a temporal part beyond its state predicates and actions.
- Freedom from deadlock: the model does not check it.
- A proof: this run checks no TLAPS proof.
- α one-to-one on values no reachable state holds of the types not enumerated: `MessageSet` (more than 2^16 values), `ElectionCluster` (more than 2^16 values), `[Node; 3]` (more than 2^16 values).
- The analyses of the fields each arm reads, of the specification in `ultrastate_tla` and of the core's source in `ultrastate_reads`, are trusted: *Step agreement on every pair* rests on them. The read-set checks test both on random nodes.
- Fingerprints are assumed not to collide on both sides at once: the exploration tells states apart by a 64-bit fingerprint, and `tla-rs` by TLC's. A collision on one side drops a reachable state there, which the equal counts of 16,415 states on each side rule out.
- No `unsafe`, no allocation, no overflow and no implicit panic in the core: they hold by construction, through the generator and the core's attributes and lints, which the build checks, not this run.
- `tla-rs`, as checker and as oracle, and rustc are trusted. The conformance gate (`make conformance`) holds `tla-rs` to TLC's recorded results, outside this run.
- That the checks catch bugs other than the control's.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit. `make check-receipts` of ultrastate compares them with the files in the checkout:

- Configuration `MCElectionCluster.cfg`: `e2d86e9e07f0a908d4ff2a5f1ad8037c2767d867caff2890ad2eded5b582f258`
- Module `MCElectionCluster.tla`: `b8a3dfffbb292478c3a0625daaf62bcecdb7d112e31b955c994f8ae276f24158`
- Module `ElectionCluster.tla`: `46e5880d6e87d4d0bed0374c8d17911c07b0601efce31b230d314a90e50be016`
- Module `ElectionNode.tla`: `b998b45457a2190b942b0e8dca5036ed0bb253e0136ceadb5bfdc9c2e821301b`
- Core `election`: `b9f4b0f343b670348f240dc362d5e52c063525e056c508c672180c0ec6d8e7bf`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included. The core counts by the code of its 33 files below their headers: its SHA-256 is that of one line `<sha256>  <path>` for each, in the order of the paths.

## Run

For information: `--verify` does not compare it.

- Check crate: `election_check`, 70 files, SHA-256 `c1f439ae83cb8a2d45aced2492d3184d63a3e73bb9d8d175e6aabd1bcfe72f89`
- Generator: `ultrastate_codegen 0.1.0 (gen)`: 103 files
- Parser: `tla-rs f1f6c668965d`: 103 files
- Inputs: `sha256 9908d3f5801c1bde6f39e6ac73654a72a5e995f7344113d825398074bbf07aaf`: 103 files
- Obligations: `checked, budget 200000000`: 103 files
- Threads: 16
- alpha: 0.0 s
- obligations: 0.1 s
- obligation_steps: 0.1 s
- control: 3.1 s
- steps: 0.0 s
- tla-rs and edges: 0.4 s
- Total: 3.7 s

Content: 05ebafb6913028f28e67f411b09e4a95af24fca911a7cd8ffd8b1e9eea7a9ec1
