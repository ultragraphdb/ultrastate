# Receipt of `paxos_single_larger`

Written by `paxos_single_larger_check receipt` from the results of the checks it ran, all of which passed; a run with a failing check writes no receipt. `paxos_single_larger_check receipt --verify` runs the checks again and fails unless everything above the section "Run" is unchanged. The last line holds the SHA-256 of every byte above that line.

## Model

- Configuration: `MCSynodClusterLarger.cfg`, root module `MCSynodClusterLarger`
- Bounds: N = 3, MaxBallot = 1, MaxDecree = 2, Buggy = FALSE
- Invariants: `TypeOK`, `Consistent` and `OutcomeChosen`
- Properties: `VotingSpec`

## Claims

Each claim holds within the bounds above.

- **Invariants of the specification.** `TypeOK`, `Consistent` and `OutcomeChosen` hold in every reachable state of the cluster specification. *Model-checked by `tla-rs`* on its 5,152,404 distinct states (26,025,479 generated, depth 59 counting the initial state as 1).
- **`VotingSpec` of the specification.** Every behaviour of the cluster specification satisfies `VotingSpec`, which states that it refines `Voting`. *Model-checked by `tla-rs`* on the same states: its state predicates hold of every initial state; its action `[A]_v` holds of every step.
- **Initial states.** α maps the generated cluster's initial states onto the specification's: equal as sets under `tla-rs`'s equality. *Checked through the oracle* on 1 initial state.
- **Successors.** The successors of every reachable state of the generated cluster, through α, equal as a set `tla-rs`'s successors of its α under `Next`, and α's inverse gives the state back from its α. *Compared in `tla-rs`'s own search*, on each state it expands: 26,025,478 successors generated (24,395,860 distinct), 26,025,478 from `tla-rs` (24,395,860 distinct), on all 5,152,404 states, as many as `ultrastate_sweep` explores of the generated cluster (26,025,478 steps, depth 58). For the successors, `tla-rs` computes `Step` once on each of its 166,654 distinct pairs of node and event.
- **α one-to-one.** α maps no two values to one, and α of `init_node(p)` is `InitNode(p)`. *Checked over every value* of each type of at most 2^16 values, each given back by α's inverse: `bool` (2), `Int` (4), `Set` (8), `Status` (3), `VoteSlot` (13), `LocalEvent` (39), `Message` (267), `Event` (306), `BallotDecreeSet` (64), `[VoteSlot; 3]` (2,197), `Option<Message>` (268); and on the 3 nodes. *Checked on the reachable states*: α's inverse gives each of the 5,152,404 reachable states back from its α (*Successors*), so no two share an α; and by *Initial states* and *Successors* α maps them onto the 5,152,404 distinct states of `tla-rs`, as many.
- **Bisimulation.** α is a one-to-one map of the generated cluster's reachable states onto the specification's that maps the initial states to the initial states and the successors of each state to those of its image: a bisimulation of the two reachable state graphs. *Follows from* *Initial states*, *Successors* and *α one-to-one*.
- **Claims of the generated cluster.** Through α, `TypeOK`, `Consistent` and `OutcomeChosen` hold in every reachable state of the generated cluster, and each of its behaviours satisfies `VotingSpec` (it refines `Voting`). *Follows from* the claims of the specification and *Bisimulation*. The exploration also checks `Consistent` on the generated cluster itself, as the core translates it: none violated.
- **Step agreement on the reachable pairs.** The generated `step` and `Step` agree, through α on the next state and the outbox, on every distinct pair of node and event the exploration applies. *Explored by `ultrastate_sweep`* and *compared by `tla-rs`*: 166,654 pairs applied, 166,654 checked.
- **Step agreement on the obligations' pairs.** The generated `step` and `Step` agree on every pair of node and event the obligations admit, each decoded by α's inverse and given back by α. *Checked through `tla-rs`*: 891,502 pairs, 165,751 of the arms' joint checks, 165,751 of these again with the unread fields at other values, 0 representing abstracted calls, 560,000 of the read-set checks.
- **Step agreement on every pair.** The generated `step` and `Step` agree on every node of `Node`, reachable or not, and every event of `Event`. *Follows from* *Step agreement on the obligations' pairs*, which hold every value of the fields an arm reads, and from two analyses: `ultrastate_tla` finds the fields each arm of `Step` reads, and `ultrastate_reads` finds in the core's source that each of the 14 arms of `step` reads no other. `docs/PROOF_TRANSFER.md` of ultrastate gives the argument.
- **Obligations.** Every arm of `Step` evaluates, keeps the node in `Node`, and sends at most the outbox's capacity of messages, each in `Message`, on every type-admitted node and every event of its tag. *Checked by `ultrastate_tla`'s obligations* with their default settings and a budget of 200,000,000 evaluations a check, arm by arm:
  - `TryNewBallot`: 18 pairs jointly; its read set confirmed on 20,000 random nodes
  - `SendNextBallot`: 27 pairs jointly; its read set confirmed on 20,000 random nodes
  - `NextBallot`: 18 pairs jointly; its read set confirmed on 20,000 random nodes
  - `SendLastVote`: 108 pairs jointly; its read set confirmed on 20,000 random nodes
  - `LastVote`: 1,944 pairs jointly; its read set confirmed on 20,000 random nodes
  - `StartPolling`: 158,184 pairs jointly; its read set confirmed on 20,000 random nodes
  - `SendBeginBallot`: 864 pairs jointly; its read set confirmed on 20,000 random nodes
  - `BeginBallot`: 162 pairs jointly; its read set confirmed on 20,000 random nodes
  - `SendVoted`: 9 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Voted`: 1,296 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Succeed`: 3,072 pairs jointly; its read set confirmed on 20,000 random nodes
  - `SendSuccess`: 12 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Success`: 36 pairs jointly; its read set confirmed on 20,000 random nodes
  - `Forget`: 1 pairs jointly; its read set confirmed on 20,000 random nodes
- **The checks catch a deliberate bug.** The control `paxos_single_larger_bug_check`, generated from the model N = 3, MaxBallot = 1, MaxDecree = 2, Buggy = TRUE, fails both checks held to this model: step agreement ("step and Step disagree") and the successor sets ("the successors of SynodCluster { nodes: [Node { me: 0, outcome: -1, last_tried: 0, prev_bal: -1, pre…"); held to its own model, both pass, step agreement at the bound of 20000 states and the successor sets at the bound of 20000 states. *Run* on one thread, each check bounded at 20,000 states.

## Disagreements

None. `tla-rs` found no invariant or property violated, α no failure, and the obligations none; `step` and `Step` agree on all 166,654 reachable pairs and all 891,502 pairs the obligations admit; the initial states agree, and so do the successors of all 5,152,404 reachable states.

## Not claimed

- Anything outside the bounds: the model's constants at other values.
- The definition that `Ballot <-[Voting] MCBallot` replaces, as the specification writes it: `tla-rs` follows the configuration's replacement. Only claims that `tla-rs` alone checks may read the definition; the generated core does not.
- Liveness: no property of the model has a temporal part beyond its state predicates and actions.
- Freedom from deadlock: the model does not check it.
- A proof: this run checks no TLAPS proof.
- α one-to-one on values no reachable state holds of the types not enumerated: `Node` (more than 2^16 values), `NodeOut` (more than 2^16 values), `MessageSet` (more than 2^16 values), `SynodCluster` (more than 2^16 values), `[Node; 3]` (more than 2^16 values), `[BallotDecreeSet; 3]` (more than 2^16 values).
- The analyses of the fields each arm reads, of the specification in `ultrastate_tla` and of the core's source in `ultrastate_reads`, are trusted: *Step agreement on every pair* rests on them. The read-set checks test both on random nodes.
- Fingerprints are assumed not to collide on both sides at once: the exploration tells states apart by a 64-bit fingerprint, and `tla-rs` by TLC's. A collision on one side drops a reachable state there, which the equal counts of 5,152,404 states on each side rule out.
- No `unsafe`, no allocation, no overflow and no implicit panic in the core: they hold by construction, through the generator and the core's attributes and lints, which the build checks, not this run.
- `tla-rs`, as checker and as oracle, and rustc are trusted. The conformance gate (`make conformance`) holds `tla-rs` to TLC's recorded results, outside this run.
- That the checks catch bugs other than the control's.

## Sources

The claims depend on the specification, the core and the errors the checks refuse, each by its SHA-256, and on `tla-rs`, by its commit. `make check-receipts` of ultrastate compares them with the files in the checkout:

- Configuration `MCSynodClusterLarger.cfg`: `43555570a7066428a8c214d1b6968fac71fbf4c9717ad0040df6a3f9b7a8ef42`
- Module `MCSynodClusterLarger.tla`: `c004fdba2395fc750d67d30a5fd257c4cb664725df3b8e4c7a66a144dcf679ba`
- Module `MCSynodCluster.tla`: `ae62178c2e199eb33c38554e356bcbf307c9072f61561281d609b9221f5c081f`
- Module `SynodCluster.tla`: `e4f598565228b6761bca6a1fa87069e6761d85485c295209ac5e1be72c845ad3`
- Module `SynodPriest.tla`: `7c9a5fa565e23fc55d508e5cfa3e26d456d3ef62172f1c82146c4a7ac1f84832`
- Module `Voting.tla`: `636453a0291c87ba29d5fa768aef77e6bb58fdab22a088250224a93cdf1138d9`
- Module `TLAPS.tla`: `168d7c1606062b35451f465c464f1d3cf609e4ca75b45f07c698cc748b2d1540`
- Module `Consensus.tla`: `c5c181338db9d7489da158daaead6e8ed47b91ca5802f64ecab02dfd379f8e21`
- Module `FiniteSetTheorems.tla`: `484bf0f9ab6a69ef45f7282f7f92dcf1e6ae139e44117b0d5a4427635818e773`
- Module `Functions.tla`: `b54ff63b7c76c327525c17c188d5f9f5e53d92f3fd701f5e2ba54f0f54391063`
- Module `Folds.tla`: `aa59063fd600bb640b2ae24dc85ef770277ef5bf7955092b76b8b471790086da`
- Module `WellFoundedInduction.tla`: `6f2f274c2e987d1edcf004d8e37b053f1f82b912e66d6a51bae0af8012ddcbec`
- Module `NaturalsInduction.tla`: `08f52420cdaaf11292ed366782b5ce5b596bb7cbe789526a1cfd8806dbf98624`
- Core `paxos_single_larger`: `12b2efd9719b027e05b26161bcf95020c307b83ebf428cd5f9d7011356bada2b`
- Version `tla-rs`: `f1f6c668965d044d0e055e080f4ce932b3903b46`
- Refused errors `conformance/refused/checks.txt`: `fa7d01b6ac4c811ae0aa4244b6eddfa13e4c8ec2407c159d9063af8a44f0b147`

A file of the specification counts whole, comments included. The core counts by the code of its 45 files below their headers: its SHA-256 is that of one line `<sha256>  <path>` for each, in the order of the paths.

## Run

For information: `--verify` does not compare it.

- Check crate: `paxos_single_larger_check`, 77 files, SHA-256 `26ee3aa4199fc2581ee336bf2821dc351df2472154617afc0a252b7ab2f0b7cd`
- Generator: `ultrastate_codegen 0.1.0 (gen)`: 122 files
- Parser: `tla-rs f1f6c668965d`: 122 files
- Inputs: `sha256 cf528dacf724b3257fec2d4d5b65103027523f343d304fc5480d597f0fd0bff8`: 122 files
- Obligations: `checked, budget 200000000`: 122 files
- Threads: 16
- alpha: 0.0 s
- obligations: 0.5 s
- obligation_steps: 0.7 s
- control: 14.0 s
- steps: 55.2 s
- tla-rs and edges: 703.1 s
- Total: 773.5 s

Content: 233f2ce6116d2b54d405e287b516c6b6e1b884fcea27633bc8c5669b9c4795fb
