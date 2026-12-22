# Why a Proof Carries Over to the Rust

A model check covers the states of one model, and the comparison of the [last chapter](how-the-comparison-works.md)
covers one crate. A proof covers more. The repository's TLAPS proofs show that the specifications of
single-decree Paxos, Multi-Paxos and Viewstamped Replication are safe at every size their assumptions allow, which means
any number of rounds and log entries, and any number of nodes, or any odd number for Viewstamped Replication. The
specification of Raft's core has no such proof at present. This chapter explains why such a
proof, which speaks only about a TLA+ specification, also holds for a running program built on the generated crate,
and under which conditions.

The argument is written out in full, for single-decree Paxos, in
[Why the proof holds for the Rust](https://github.com/ultragraphdb/ultrastate/blob/main/docs/PROOF_TRANSFER.md). This
chapter gives its structure and the reasons behind each step.

## Why the model check is not enough

For a crate generated from the model you checked, a proof adds little: the model check already visited every state that
crate can reach. But production crates are larger. A single-decree Paxos crate for three nodes, 50 ballots and two
decrees has 7.5 × 10¹⁵ possible nodes, and a cluster of them has far more states than any exploration could visit. For such a crate, neither the model check
nor `edges` can run to the end.

Two results, each of which scales, take their place:

| | It says | For | Established by |
|---|---|---|---|
| **A** | The specification is safe | every size the proof's assumptions allow | the TLAPS proof |
| **B** | The Rust `step` computes the specification's `Step` | one crate, at its own constants | `obligation_steps` |

Neither result needs to visit the reachable states. The proof reasons about a single step from an arbitrary state, as
[Beyond the Bounds](beyond-the-bounds.md) shows, and `obligation_steps` enumerates the fields each arm reads, not the
states of the cluster. That is why they reach crates the explorations cannot. And each is useless alone: **A** says
nothing about Rust, and **B** says nothing about safety.

## The claim

Fix a crate generated from the specification that was proved, with constants that satisfy the proof's assumptions, and
whose checks `alpha` and `obligation_steps` pass. Then in every execution of a program that runs this crate on each
node, and follows the rules listed below, the proved claims hold at every moment. For Paxos: all decisions the nodes
hold or have reported are equal, and each was chosen by a majority in one ballot. Messages may be lost, duplicated,
delayed and reordered, and nodes may crash and restart.

The rest of the chapter shows why.

## From program to specification, one step at a time

The idea is to show that every execution of the program *is* a behavior of the specification, seen through α. Then
everything the proof says about the specification's behaviors applies to the program.

A real program runs its nodes concurrently, but the nodes share nothing except messages. An execution in which two
nodes act at the same moment is therefore equivalent to one in which they act one after the other, and
it suffices to consider executions of single steps. Set crashes aside for a moment; the next section brings them back.

The argument is an induction over those steps. Its hypothesis is that every Rust node is `decode` of the node in some
state the specification reaches, and that the specification's `net` holds every message sent so far.

- **At the start,** the hypothesis holds because `init_node(p)` equals `decode(InitNode(p))` for every node, which the
  check `alpha` established, and no message has been sent yet, as in `Init`.
- **In a step,** node `p` takes an event `e`: a local event, or a message that was sent to `p`, since the program
  delivers no other (rule 3 below). By hypothesis, its Rust node is `decode(t)` for a specification node `t`
  in a reachable state. Result **B** applies to `t` and `e`, so `step` returns `decode(Step(t, e))`: the same next node
  and the same messages as the specification. That is the action `Take(p, e)` of the cluster, or, if nothing changed and
  nothing new was sent, a stuttering step. Either way, the hypothesis holds after the step.
- **The network** cannot break it either. The specification's `net` only grows, and any message in it can be taken at
  any time, any number of times, or never. Whatever the real network does with a message, the specification has a
  matching behavior.

One point in the step needs care. Result **B** holds for every node in the set `Node` and every event in `Event`, but is
the specification's `t` always in `Node`, and every message sent in `Message`? In a reachable state, yes: the type
invariant `TypeOK`, which the proof establishes along with everything else, says exactly that. This is why
`obligation_steps` compares *every* node of the right type instead of only the reachable ones. It never has to know
which nodes are reachable, a question it could not answer for a large crate, because the proof guarantees that the
reachable ones are among those it compared.

## Crashes

A crash is where a program and a specification differ most. The specification has a restart event, `Forget` in Paxos,
which keeps the stored fields of a node and resets the rest. A real crash can strike between any two instructions, after
a node has sent messages that its disk never recorded.

The argument handles this by rewriting the execution. Take the first crash of node `p`, and find the latest step of `p`
whose stored fields are on the disk. Delete the steps `p` took after it, and replace the crash with the restart event.
If the program stored every node before handing over its messages, no node, `p` included, can have received a message
from a deleted step, and if no second process ran as `p` meanwhile, nobody notices the deletion; and the restarted node,
built from the stored fields with the others reset, is exactly what the restart event produces. Repeating this for every
crash yields an execution without crashes that reaches the same nodes, to which the induction above applies.

Everything in this rewriting depends on the program: on the order in which it stores and sends, on what it stores, and
on how it restarts. The specification assumes these things; only the program can make them true.

## What the program must do

The claim holds for programs that keep six rules, which no generated code can enforce:

1. **Start** each node `p` at `init_node(p)`, with a distinct `p` for each node, and store it before its first step.
2. **Change the state only through `step`,** one event at a time, keeping the node it returns.
3. **Deliver only messages that were sent in this execution,** unaltered, and only to the node they name. Loss, delay,
   duplication and reordering are allowed; forged, corrupted or foreign messages are not.
4. **Store first, and store whole.** Before a message is handed to anyone, the node itself included, and before anyone
   acts on a decision, store the node's persistent fields where a crash cannot reach them, all of them together and in
   the order of the steps.
5. **Restart from the last node stored,** never an older one, with the other fields as the restart event leaves them.
   A node that has lost its stored fields must not return under its old number.
6. **Run each node once.** At most one process may act as node `p` at any time.

Rule 4 is the easiest to break. A program that stores `prevBal`, crashes, and never stores `prevDec`, restarts with a
vote for a decree it never voted for, and its next report can make two nodes decide differently. Rule 6 breaks easily in
the cloud: a scheduler that takes a machine for dead and starts its node elsewhere, while the old process still runs,
creates two copies of one node, and both vote. The election in [Running the Protocol](running-the-protocol.md) followed
rules 4 and 6, and when you deleted a vote by hand, you broke rule 5 and got two leaders.

## What remains trusted

The argument removes the need to trust the generator, but not the need to trust everything:

- **The proof tools:** `tlapm` and the provers it calls, for result **A**.
- **`tla-rs`,** which evaluates `Step` for result **B**, and the assumption that it reads the specification as `tlapm`
  does.
- **The read analyses and α,** which are tested programs, not proved ones.
- **The binding of files to results:** that the crate is the one that was checked, and its specification the one that
  was proved. The receipts record both by SHA-256, and `make check-receipts` compares the hashes, but it runs no check,
  so a receipt is trusted to come from a passing run.
- **What is compared by eye:** that the crate's constants satisfy the proof's assumptions, and that the generated
  `Cargo.toml` names no dependency or build script.
- **The compiler and the hardware,** which build and run the checked source.
- **The argument itself,** which people wrote and no machine has checked.

## What does not follow

Some things lie outside the claim, however carefully the rules are kept:

- **Liveness.** Only safety is proved. Nothing shows that a decision is ever reached.
- **An unchecked crate.** A crate generated for five nodes needs its own run of `alpha` and `obligation_steps`. It needs
  no new proof.
- **Life past the crate's bounds.** A crate stops at its largest ballot, term or log length. The proof covers every
  bound, but not a program that works around the one its crate has.
- **Intent.** The proof shows that the specification is safe, not that it says what you meant. That gap is closed only
  by reading it against the paper, as the chapters on protocols from papers do.

## Check your understanding

<details>
<summary>Why does <code>obligation_steps</code> compare every node of the right type, rather than only the reachable
ones?</summary>

For a large crate, nobody can compute which nodes are reachable. The proof's type invariant guarantees that every
reachable node is of the right type, so comparing all of them covers the reachable ones without knowing which they
are.

</details>

<details>
<summary>The proof holds for every size. Why must a crate for five nodes still be checked?</summary>

The proof speaks about the specification. Only `obligation_steps` shows that a particular crate computes the
specification's `Step`, and it shows this at that crate's constants alone.

</details>

<details>
<summary>A program sends its messages and then stores the node. Which step of the argument fails?</summary>

The treatment of crashes. A crash after the send and before the store leaves a message from a step whose node was
never stored. The rewritten execution deletes that step, but another node may already have received its message, and
then the rewritten execution is not one the specification allows.

</details>

## What comes next

With the concepts in place, the next part applies the method to protocols from published papers, starting with the
problem they all solve.

