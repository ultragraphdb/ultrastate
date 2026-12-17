# Receipt of `paxos_multi`

Written by `paxos_multi_check receipt` from the results of the checks it ran, all of which passed; a run with a failing check writes no receipt. `paxos_multi_check receipt --verify` runs the checks again and fails unless everything above the section "Run" is unchanged. The last line holds the SHA-256 of every byte above that line.

## Model

- Configuration: `MCParliamentCluster.cfg`, root module `MCParliamentCluster`
- Bounds: N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = FALSE
- Invariants: `TypeOK`, `Consistent`, `OutcomeChosen` and `Ordering`
- Properties: `OrderingInBallot`

## Claims

Each claim holds within the bounds above.

- **Invariants of the specification.** `TypeOK`, `Consistent`, `OutcomeChosen` and `Ordering` hold in every reachable state of the cluster specification. *Model-checked by `tla-rs`* on its 3,058,495 distinct states (21,995,972 generated, depth 36 counting the initial state as 1).
- **`OrderingInBallot` of the specification.** Every behaviour of the cluster specification satisfies `OrderingInBallot`. *Model-checked by `tla-rs`* on the same states: its action `[A]_v` holds of every step.
- **Initial states.** α maps the generated cluster's initial states onto the specification's: equal as sets under `tla-rs`'s equality. *Checked through the oracle* on 1 initial state.
- **Successors.** The successors of every reachable state of the generated cluster, through α, equal as a set `tla-rs`'s successors of its α under `Next`, and α's inverse gives the state back from its α. *Compared in `tla-rs`'s own search*, on each state it expands: 16,442,032 successors generated (16,257,836 distinct), 21,995,971 from `tla-rs` (16,257,836 distinct), on all 3,058,495 states, as many as `ultrastate_sweep` explores of the generated cluster (16,442,032 steps, depth 35). For the successors, `tla-rs` computes `Step` once on each of its 134,869 distinct pairs of node and event.
- **α one-to-one.** α maps no two values to one, and α of `init_node(p)` is `InitNode(p)`. *Checked over every value* of each type of at most 2^16 values, each given back by α's inverse: `bool` (2), `Int` (4), `Set` (8), `Status` (3), `Vote` (9), `LocalEvent` (7), `Message` (13,380), `Event` (13,387), `BallotDecreeSet` (16), `[Int; 2]` (9), `[Vote; 2]` (81), `[Set; 2]` (64), `[BallotDecreeSet; 2]` (256); and on the 3 nodes. *Checked on the reachable states*: α's inverse gives each of the 3,058,495 reachable states back from its α (*Successors*), so no two share an α; and by *Initial states* and *Successors* α maps them onto the 3,058,495 distinct states of `tla-rs`, as many.
- **Bisimulation.** α is a one-to-one map of the generated cluster's reachable states onto the specification's that maps the initial states to the initial states and the successors of each state to those of its image: a bisimulation of the two reachable state graphs. *Follows from* *Initial states*, *Successors* and *α one-to-one*.
- **Claims of the generated cluster.** Through α, `TypeOK`, `Consistent`, `OutcomeChosen` and `Ordering` hold in every reachable state of the generated cluster, and each of its behaviours satisfies `OrderingInBallot`. *Follows from* the claims of the specification and *Bisimulation*. The exploration also checks `Consistent` on the generated cluster itself, as the core translates it: none violated.
- **Step agreement on the reachable pairs.** The generated `step` and `Step` agree, through α on the next state and the outbox, on every distinct pair of node and event the exploration applies. *Explored by `ultrastate_sweep`* and *compared by `tla-rs`*: 134,869 pairs applied, 134,869 checked.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit, each decoded by α's inverse and given back by α. *Checked through `tla-rs`*: 1,408,735,906 pairs, 704,207,953 of the arms' joint checks, 704,207,953 of these again with the unread fields at other values, 0 representing abstracted calls, 320,000 of the read-set checks.
- **Step agreement on every pair.** The generated `step` and `Step` agree on every node of `Node`, reachable or not, and every event of `Event`. *Follows from* *Step agreement on the obligations' pairs*, which hold every value of the fields an arm reads, and from two analyses: `ultrastate_tla` finds the fields each arm of `Step` reads, and `ultrastate_reads` finds in the core's source that each of the 8 arms of `step` reads no other. `docs/PROOF_TRANSFER.md` of ultrastate gives the argument.
- **Obligations.** Every arm of `Step` evaluates, keeps the node in `Node`, and sends at most the outbox's capacity of messages, each in `Message`, on every type-admitted node and every event of its tag. *Checked by `ultrastate_tla`'s obligations* with their default settings and a budget of 700,000,000 evaluations a check, arm by arm:
  - `TryNewBallot`: 162 pairs jointly; its read set confirmed on 20,000 random nodes
  - `NextBallot`: 118,098 pairs jointly; its read set confirmed on 20,000 random nodes
  - `LastVote`: 688,747,536 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Propose`: 1,889,568 pairs jointly; its read set confirmed on 20,000 random nodes
  - `BeginBallot`: 15,552 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Voted`: 13,436,928 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Success`: 108 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Forget`: 1 pairs jointly; its read set confirmed on 20,000 random nodes
- **The checks catch a deliberate bug.** The control `paxos_multi_bug_check`, generated from the model N = 3, MaxBallot = 1, MaxDecree = 1, MaxNumber = 1, Buggy = TRUE, fails both checks held to this model: step agreement ("step and Step disagree") and the successor sets ("the successors of ParliamentCluster { nodes: [Node { me: 0, outcome: [1, -1], last_tried: 0, next_ba…"); held to its own model, both pass, step agreement at the bound of 20000 states and the successor sets at the bound of 20000 states. *Run* on one thread, each check bounded at 20,000 states.

## Disagreements

None. `tla-rs` found no invariant or property violated, α no failure, and the obligations none; `step` and `Step` agree on all 134,869 reachable pairs and all 1,408,735,906 pairs the obligations admit; the initial states agree, and so do the successors of all 3,058,495 reachable states.

## Not claimed

- Anything outside the bounds: the model's constants at other values.
- `NodeOut` as the specification writes it, for `tla-rs`: the configuration replaces it, and `tla-rs` checked the replacement. The outbox's capacity comes from the specification's `NodeOut`, and the obligations check every step's outbox against it.
- The definition that `Ballot <-[Voting] MCBallot` replaces, as the specification writes it: `tla-rs` follows the configuration's replacement. Only claims that `tla-rs` alone checks may read the definition; the generated core does not.
- Liveness: no property of the model has a temporal part beyond its state predicates and actions.
- Freedom from deadlock: the model does not check it.
- A proof: this run checks no TLAPS proof.
- α one-to-one on values no reachable state holds of the types not enumerated: `Node` (more than 2^16 values), `MessageSeq3` (more than 2^16 values), `NodeOut` (more than 2^16 values), `MessageSet` (more than 2^16 values), `ParliamentCluster` (more than 2^16 values), `[Node; 3]` (more than 2^16 values), `[[BallotDecreeSet; 2]; 3]` (more than 2^16 values).
- The analyses of the fields each arm reads, of the specification in `ultrastate_tla` and of the core's source in `ultrastate_reads`, are trusted: *Step agreement on every pair* rests on them. The read-set checks test both on random nodes.
- Fingerprints are assumed not to collide on both sides at once: the exploration tells states apart by a 64-bit fingerprint, and `tla-rs` by TLC's. A collision on one side drops a reachable state there, which the equal counts of 3,058,495 states on each side rule out.
- No `unsafe`, no allocation, no overflow and no implicit panic in the core: they hold by construction, through the generator and the core's attributes and lints, which the build checks, not this run.
- `tla-rs`, as checker and as oracle, and rustc are trusted. The conformance gate (`make conformance`) holds `tla-rs` to TLC's recorded results, outside this run.
- That the checks catch bugs other than the control's.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit. `make check-receipts` of ultrastate compares them with the files in the checkout:

- Configuration `MCParliamentCluster.cfg`: `7871dfb533b27e87546c06eb8588c10c68ad449c80ed8d2f4a5603038c714b6a`
- Module `MCParliamentCluster.tla`: `0318a14c8221cc505ebaa2594bd240d6b7df9f928f9380f8a6259742677cf186`
- Module `ParliamentCluster.tla`: `55d6e2ef23cacf5bb3588c73e81281dfaa624297d3fa7cb2b362b0e374dd134d`
- Module `ParliamentLegislator.tla`: `8126cf8f0eb106bbdd5297ec37149a7b0ec30745f3fdbfefd28c8dd2fe19d319`
- Module `BoundedSeq.tla`: `3147ada1b02c5c034ace11a1317f39d411e446cbe13e7365ad71b60e16ba8f34`
- Module `Voting.tla`: `636453a0291c87ba29d5fa768aef77e6bb58fdab22a088250224a93cdf1138d9`
- Module `TLAPS.tla`: `168d7c1606062b35451f465c464f1d3cf609e4ca75b45f07c698cc748b2d1540`
- Module `Consensus.tla`: `c5c181338db9d7489da158daaead6e8ed47b91ca5802f64ecab02dfd379f8e21`
- Module `FiniteSetTheorems.tla`: `484bf0f9ab6a69ef45f7282f7f92dcf1e6ae139e44117b0d5a4427635818e773`
- Module `Functions.tla`: `b54ff63b7c76c327525c17c188d5f9f5e53d92f3fd701f5e2ba54f0f54391063`
- Module `Folds.tla`: `aa59063fd600bb640b2ae24dc85ef770277ef5bf7955092b76b8b471790086da`
- Module `WellFoundedInduction.tla`: `6f2f274c2e987d1edcf004d8e37b053f1f82b912e66d6a51bae0af8012ddcbec`
- Module `NaturalsInduction.tla`: `08f52420cdaaf11292ed366782b5ce5b596bb7cbe789526a1cfd8806dbf98624`
- Core `paxos_multi`: `0a8217354082836d40d8f512650b897440de19cd6e81848827cfe17b408f3e09`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included. The core counts by the code of its 40 files below their headers: its SHA-256 is that of one line `<sha256>  <path>` for each, in the order of the paths.

## Run

For information: `--verify` does not compare it.

- Check crate: `paxos_multi_check`, 79 files, SHA-256 `1cb8e2ee31ef72c5333172fa3a35e7e0a8caebd192b44d597b778f20a5d78eb4`
- Generator: `ultrastate_codegen 0.1.0 (gen)`: 119 files
- Parser: `tla-rs f1f6c668965d`: 119 files
- Inputs: `sha256 37b161f1d9c68f01af1764eb24f8b911f40e477c782f591021d7f6c7d9eeddf2`: 119 files
- Obligations: `checked, budget 700000000`: 119 files
- Threads: 16
- alpha: 0.1 s
- obligations: 794.1 s
- obligation_steps: 454.4 s
- control: 10.4 s
- steps: 12.9 s
- tla-rs and edges: 200.2 s
- Total: 1472.0 s

Content: df4b56e7d108eab08a74b75e0fddbe2e6030d198848111707109b8858d72204d
