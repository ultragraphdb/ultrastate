# Glossary

The glossary defines the terms the book uses in a specific sense, with a link to the chapter that introduces each. Terms
of TLA+ and of UltraState come first; the second section maps the book's own words for protocol concepts onto those of
the papers.

## TLA+ and UltraState

**Action.** A formula that relates a state to its successor, with primed variables such as `nodes'` for the values in
the next state. An action describes which steps are allowed, not how to compute one, so a state may have several
successors or none. See [Writing the Specification](writing-the-specification.md).

**α (alpha).** The function that maps a value of the generated Rust to the TLA+ value it stands for, such as a `Node`
struct to a record. The comparison requires α to be one-to-one; its inverse is `decode`. See
[How the Comparison Works](how-the-comparison-works.md).

**Arm.** One case of `Step`'s `CASE`, which handles the events of one tag, and the Rust function generated from it. The
obligations, the read sets and `obligation_steps` all work arm by arm.

**Behavior.** An infinite sequence of states, one possible history of the system. A specification describes a set of
behaviors, and a claim holds if it holds in every one of them.

**Bisimulation.** A relation between two state graphs under which each state of one has a counterpart in the other and
every step on one side is matched by a step on the other. The receipt's claim that α is a bisimulation of the reachable
state graphs is what makes an invariant checked on the specification hold for the generated cluster.

**Bound.** A constant of the model that limits its size, such as the number of nodes or the highest ballot. A model
check covers only the bounds of its configuration; a proof lifts them. See [Checking the
Design](checking-the-design.md).

**`BSeq(S, n)`.** The sequences over `S` of length at most `n`, defined in the module `BoundedSeq`. The subset uses it
instead of TLA+'s unbounded sequences, and the generator turns it into an array with a length. See
[The TLA+ Subset](the-tla-subset.md).

**Check crate.** The crate that `gen --check_crate` writes beside the core, `<name>_check`, whose binary compares the
core with the specification in the modes `plain`, `steps`, `edges`, `obligation_steps`, `alpha` and `receipt`. See
[Commands Reference](commands-reference.md#the-check-crate-compare-the-rust-with-the-specification).

**Cluster.** The second module of a specification, which joins the nodes to a network and defines `Init`, `Next` and the
claims; also the Rust state the generator writes from it, which the checks explore.

**Configuration.** The `.cfg` file of a model, which fixes the constants and names the initial predicate, the next-state
action, the invariants and the properties to check. `tla-rs` and `gen` read the same configuration, so the crate and
the checked model share their constants.

**Control.** A check crate generated from a deliberately broken model, such as the election whose nodes forget their
vote in a crash. A receipt requires the control's checks to fail, which shows that the checks can fail at all.

**Core.** The crate generated from the node module: the types, `init_node` and `step`. It is `no_std`, allocates nothing
and cannot panic, and it is the part of the generated code that your program runs.

**Counterexample.** The shortest behavior that `tla-rs` finds in which a claim fails, printed state by state.

**Counterexample to induction.** A state in which an invariant holds but from which one step leads to a state where it
fails. Such a state need not be reachable; it shows that the invariant must be strengthened before induction can prove
it. See [Beyond the Bounds](beyond-the-bounds.md).

**Deadlock.** A reachable state from which no step leads on. `tla-rs` reports it unless the configuration says
`CHECK_DEADLOCK FALSE`, as it should for a protocol that may end. See [Checking the
Design](checking-the-design.md#when-no-step-is-possible).

**Edge.** One step from a state to a successor. The mode `edges` compares the successors of every reachable state of the
generated cluster with those `tla-rs` computes from `Next`.

**Event.** What a node reacts to: a local event, such as a crash or a decision to campaign, or a message it receives.
Every event is a record with a `tag`, and `Event` is the set of all of them.

**Exploration.** The breadth-first search over the generated cluster's reachable states that `ultrastate_sweep`
performs, and on which the modes `plain`, `steps` and `edges` run.

**Fingerprint.** A hash by which an explorer tells states apart without storing them whole: 64 bits in the
exploration, TLC's in `tla-rs`. A collision on one side would drop a reachable state there, which equal state counts on
both sides rule out; the receipts assume that both sides do not collide at once.

**History variable.** A variable of the cluster that records something no node keeps but a claim needs, such as every
vote ever cast. It affects no step and is not part of the generated core.

**Induction over steps.** The method behind every proof in the book: show that a predicate holds in every initial state
(*initiation*) and that every step from a state where it holds leads to one where it holds (*consecution*). The
predicate then holds in every reachable state, for every size. A predicate with both properties is an *inductive
invariant*.

**Invariant.** A predicate that must hold in every reachable state, such as `OneLeader`. An invariant states a safety
property.

**Liveness.** A property that something good eventually happens, such as that a leader is eventually elected. The book's
checks and proofs establish safety only. A failing invariant such as `NoLeader` shows that an outcome can be reached,
not that it eventually is.

**Model.** A specification together with a configuration that fixes its bounds: the finite instance that `tla-rs`
checks and that `gen` generates from.

**Model checker.** A program that explores every reachable state of a finite model and checks the claims in each.
`tla-rs` is an explicit-state model checker: it stores every distinct state it reaches.

**Node.** One participant of the protocol, and the TLA+ record `Node` that holds its state. A node's state changes only
through `Step`.

**Obligation.** A condition that `gen` checks on every type-admitted node and every event before it writes the crate:
the arm evaluates without error, the next node lies in `Node`, and the messages sent fit the outbox and lie in
`Message`. See [The TLA+ Subset](the-tla-subset.md#what-the-generator-proves-before-it-writes).

**Oracle.** `tla-rs` in the role of evaluating TLA+ for the check crate: it computes `Step` and `Next` on the states
the checks give it, so that the Rust's answers can be compared with the specification's.

**Property.** A claim about behaviors rather than single states, listed under `PROPERTY` in the configuration, such as
the refinement `VotingSpec`. The generator leaves properties to `tla-rs`.

**Proof record.** The file `proof/proof.receipt.md` of an example, written by `make check-proofs`, which records that
every proof obligation of each module passed and that `tla-rs` evaluated the proof's assumptions to true, with the
SHA-256 of every file the proof depends on.

**Reachable state.** A state that some behavior of the model reaches from an initial state. A model check covers the
reachable states; `obligation_steps` and the obligations also cover the type-admitted states no behavior reaches.

**Read set.** The fields of the node that an arm reads. `obligation_steps` and the obligations vary only these and keep
the others fixed, which makes checking every node feasible. Two independent analyses compute the read sets, one of the
specification and one of the Rust source. See [How the Comparison Works](how-the-comparison-works.md).

**Receipt.** The file `<name>.receipt.md` that the check crate writes when every check passes. It names the model, each
claim with the check behind it, what is not claimed, and the SHA-256 of every source file. `make check-receipts`
compares those hashes with the checkout without running any check.

**Refinement mapping.** A translation of one specification's state into another's, written with `INSTANCE … WITH`, by
which a detailed specification can be shown to implement an abstract one, such as the Synod cluster implementing
Lamport's `Voting`. See [Single-Decree Paxos](single-decree-paxos.md).

**Safety.** A property that something bad never happens, such as two leaders in one term. Every invariant is a safety
property. See [Why Agreement Is Hard](why-agreement-is-hard.md).

**Sentinel.** A value outside a field's domain that stands for "none", such as `NoBallot == -1`, since TLA+ has no
`Option`. The generator turns a domain with a sentinel into an `Option` or a constant.

**State.** The values of all variables of a model at one moment: every node and every message sent so far, and any
history variables.

**`Step` and `step`.** `Step(s, e)` is the TLA+ operator that gives a node's next state and the messages it sends, for a
node `s` and an event `e`. `step` is the Rust function generated from it. The central claim of UltraState is that the
two agree on every node and event.

**Step agreement.** The claim that `step` and `Step` return the same result, through α, on a pair of node and event. The
mode `steps` checks it on the pairs the exploration meets, `obligation_steps` on every pair the types admit.

**Stuttering.** A step that leaves every variable of a specification unchanged. Allowing it, through `[][Next]_vars`,
lets a more detailed specification implement a more abstract one, whose variables stay unchanged in the detailed
specification's extra steps.

**Subset.** The part of TLA+ that the generator accepts, called *TLA-core* in the repository: finite types, a pure,
total and deterministic step, and a cluster of a fixed shape. See [The TLA+ Subset](the-tla-subset.md).

**TLA+.** The specification language by Leslie Lamport in which the book's protocols are written, based on set theory
and temporal logic.

**TLAPS.** The TLA+ Proof System, which checks proofs written in TLA+ with automatic provers. The book uses it to prove
the examples safe at every size their assumptions allow. See [Beyond the Bounds](beyond-the-bounds.md).

**`tla-rs`.** The model checker and TLA+ evaluator the book uses, both to check a model and as the oracle of the check
crates. `make conformance` holds it to the results of TLC, the original TLA+ model checker.

**Type-admitted state.** A node, or a pair of node and event, that the types of the specification allow, whether or not
any behavior reaches it. The obligations and `obligation_steps` cover all of them.

**`TypeOK`.** The conventional name of the invariant that every variable stays within its type. A model check checks it
on the reachable states, and the proofs include it in their inductive invariant.

**`ultrastate_sweep`.** The crate that explores the generated cluster's reachable states, on which the check crate
runs its explorations.

## The book's words for protocol concepts

The papers use different words for the same ideas. The book uses one word for each, and the table maps it onto the
papers'.

| The book | Single-decree Paxos | Multi-Paxos | Raft | VSR |
|---|---|---|---|---|
| server | priest | legislator | server | replica |
| round | ballot | ballot | term | view |
| leader | | president | leader | primary |
| list | | | log | log |
| line of the list | | decree number | entry, at an index | operation, at an op-number |
| decided | chosen | passed | committed | committed |

VSR adds three words for the messages of a view change: a *call* is `StartViewChange`, a *letter* is `DoViewChange`,
in which a server sends its whole list to the new leader, and *start* is `StartView`. A server *confirms* a line with
`PrepareOk`. In single-decree Paxos there is no leader: any priest may start a ballot, and the ballot's number decides
which one counts.

**Majority, quorum.** A set of more than half the nodes. Any two majorities share a node, which is what lets a new
round learn what an earlier one decided. See [Why Agreement Is Hard](why-agreement-is-hard.md).

**Promise.** A node's commitment not to vote in any round lower than the one it has joined. Breaking it lets two rounds
decide different values, as the Paxos chapter shows by removing it.
