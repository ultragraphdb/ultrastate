# Why the proof about the specification holds for the Rust

TLAPS proves that the TLA+ specification of single-decree Paxos is safe. This document shows why the
generated Rust is then safe too: what exactly follows, from which facts, which check establishes each
fact, and what remains trusted. It is written to be attacked. Each step names the check or the file to
look at.

The argument is written out for single-decree Paxos. [The other examples](#the-other-examples) says what
changes for Multi-Paxos and Viewstamped Replication, whose specifications are proved safe too, and for Raft, whose
specification has no proof at present.

## The claim

Fix a crate that `gen` generated from [`SynodCluster`](../examples/paxos/paxos_single/spec/SynodCluster.tla)
with `Buggy = FALSE` and some `N`, `MaxBallot` and `MaxDecree`, and whose checks `alpha` and
`obligation_steps` pass.

> **Theorem.** In every execution of `N` nodes that run this crate under the
> [rules for the calling program](#what-the-calling-program-must-do), at every moment: all outcomes that
> nodes then hold, or have reported so far, are the same, and each is a decree for which a majority voted
> in one ballot.

The messages may be lost, duplicated, delayed and reordered, and nodes may crash and restart.

Two results make up the proof, and neither is enough alone:

| | Says | For | Established by |
|---|---|---|---|
| **A** | The specification is safe | every `N`, `MaxBallot`, `MaxDecree` | [the TLAPS proof](../examples/paxos/paxos_single/proof) |
| **B** | The Rust `step` computes the specification's `Step` | one crate, at its own constants | the crate's check, `obligation_steps` |

**A** carries over to a crate because it holds for every size, the crate's among them. **B** must be
checked for each crate. No one has proved `gen` correct, and nothing here assumes it is: `gen` may have
errors, and the checks of each crate look for them. The source must be what `gen` wrote, not edited since:
[what shows that](#what-binds-the-claims-to-the-files).

## Notation

- `Node` and `Event` are the specification's sets of nodes and events; `Step(t, e)` is a record of the
  next node and the messages sent. [`SynodPriest.tla`](../examples/paxos/paxos_single/spec/SynodPriest.tla)
  defines them.
- `step(n, e)` is the generated function, on Rust values.
- **α** maps a Rust value to the TLA+ value it stands for: a struct to a record, an array to a function,
  a bit set to a set, an integer to itself. `decode` is its inverse.

α of a Rust value that `decode` gives is the TLA+ value it was decoded from; the check tests this on every
value it uses. Two Rust values could still have one α, if α left something out. So the check compares
`step` with `Step` as Rust values: `step` must give exactly what `decode` gives for the result of `Step`.

## The theorem, from four lemmas

**Lemma 1 (start).** `init_node(p)` = `decode(InitNode(p))` for each node `p`.

**Lemma 2 (step).** For *every* `t` in `Node`, reachable or not, and *every* `e` in `Event`:
`step(decode(t), decode(e))` = `decode(Step(t, e))`.

**Lemma 3 (types).** In every reachable state of `SynodCluster`, each node is in `Node` and each message
sent is in `Message`.

**Lemma 4 (restart).** Take an execution up to some moment, with crashes before it. There is an execution
without crashes in which, at that moment, every node is the same, and every message that has left a node
has been sent.

*Proof of Lemma 4.* Take the first crash, of node `p`. The store then holds five fields of some node of `p`:
by rule 1 it has held such fields since before `p`'s first step, and by rule 4 always five of one node. Let `n`
be the latest node of `p` before the crash that has these fields. Delete the steps that `p` took after `n`, and
let `p` take `Forget` in place of the crash.

- *No one notices.* Suppose a message of a deleted step was handed over, be it to `p` itself. By rule 4, that
  was before the crash, and the store then held the fields of the node that this step gave or of one after it.
  Since stores follow the order of the steps, the store held such fields at the crash too. So `n` is not
  before that step, and the step was not deleted. Hence no remaining step takes a message that only a deleted
  step sent. By rule 6, no other process took steps as `p` meanwhile.
- *`p` goes on the same.* By rule 5, the restarted node has the five stored fields of `n`, and the others as
  `Forget` leaves them. That is the node that `step(n, Event::forget())` gives, since `Forget` changes
  no stored field and gives each other field one value, whatever it was.
- *No report is lost.* `p` reported no outcome that only a deleted step wrote, by rule 4 again.

Repeat this for the next crash. ∎

*Proof of the theorem.* By Lemma 4, take an execution without crashes. Nodes share nothing but messages, so
it is equivalent to one in which they step one at a time. By induction on its steps, each node is
`decode` of its node in a state that `SynodCluster` reaches, whose `net` holds every message sent so far.

- *Start.* Lemma 1. No message has been sent, as in `Init`.
- *Step.* Let node `p` take event `e`. By the induction hypothesis, `p`'s node is `decode(t)`, with `t` the
  node of `p` in a state that `SynodCluster` reaches. By Lemma 3, `t` is in `Node`. The event is a local
  one, in `LocalEvent`, or a message that was sent to `p`, in `Message` by Lemma 3. So Lemma 2 applies: the
  new node and the messages sent are those of `Step`. This is the action `Take(p, e)` of `SynodCluster`, or,
  if it changes no node and sends nothing new, a step in which the specification stutters.
- *Loss, delay, duplication, reordering.* `net` only grows, and any message in it may be taken at any
  time, again, or never.

`SynodCluster` satisfies `Consistent` and `OutcomeChosen` in every state it reaches, by **A**. Both speak
only of `outcome` and of votes cast, so they hold of the Rust nodes at that moment. An outcome reported
earlier is still held: the step that wrote it was stored, so Lemma 4 keeps it, and no arm of `Step` changes
an `outcome` that is not `NoDecree`. So `Consistent` compares it with those held now. ∎

The variable `votes` of `SynodCluster` records each vote as it is cast. `Step` does not read it, so the
Rust needs no counterpart.

Lemma 3 is part of **A**: `TypeOK` is the first conjunct of the invariant `SynodInv`, which
`SynodInvariantHolds` proves. This is what lets a check over *typed* nodes be enough. The check never has
to know which nodes are reachable.

Lemma 1 is a comparison of `N` values, which the check `alpha` makes. **Lemma 2 carries the weight.** It
speaks of more nodes than any computer can visit: 7.5 × 10¹⁵ for 3 nodes, 50 ballots and 2 decrees. The
rest of this document shows why finitely many comparisons decide it.

## Lemma 2: why finitely many comparisons decide every node

`Step` is a `CASE` with one arm for each kind of event, and `step` a `match` with the same arms. Fix an
arm. The argument has three parts: what the arm can depend on, what it can do with the rest, and why two
values for the rest are enough.

### 1. Which fields an arm reads

Two separate programs find the fields of the node that an arm reads:

- `ReadAnalyzer` in [`ultrastate_tla`](../crates/ultrastate_tla), from the parsed specification;
- [`ultrastate_reads`](../crates/ultrastate_reads), from the source of the generated crate.

Both walk the arm's expression, enter each function it calls, and follow the node through variables.
Both err on one side: an expression they do not recognize counts as a read of the *whole* node.

A field is **read** when its value is used for anything: in a condition, an index or an argument, or as
a value written to some field or message. Passing the node on is no read, and neither is leaving a field
as it was. Copying `nextBal` into `prevBal` reads `nextBal`.

The check fails unless each arm of `step` reads only fields that the same arm of `Step` reads. Call the
latter `F`, and the other fields `U`. On both sides, then, every field of `U` is unread.

### 2. What an arm can do with a field it does not read

**Lemma 2a (shape).** Fix the event and the values of the fields in `F`. Then, on either side:

1. the messages sent are fixed;
2. each *part* of each field of `U` in the next node is either **kept**, the part of the node that the arm
   was given, or a **constant**; which of the two, and which constant, is fixed.

A *part* is a Boolean, an integer, a string, or a set, sequence or tagged union taken whole. A record, a
tuple or a function is split into the parts of its components.

*Proof.* Everything the arm computes, other than the node passed on, is computed from the event, constants
and the fields of `F`, or the analysis would have recorded another read. That includes each condition, so
the path through the arm is fixed, and so are the messages and each value written. The node passed on
starts as the one given. It changes only by writes to a whole field, to an item of an array, or to a named
field of such an item, at places and with values that are fixed. A part under no write is kept, and a part
under one is a constant. ∎

This proof reads the source as ordinary Rust. `ultrastate_reads` refuses a source in which that reading would
be wrong:

- **State beyond the arguments of a function**: a `static`, `unsafe` code, a foreign function, or the standard
  library. What remains has no clock, no environment and no memory of earlier calls.
- **Code that differs between builds**: an attribute such as `cfg`, or a macro other than `assert!` and
  `debug_assert!`. Those two can only [panic](#overflow-and-panics).
- **A name that means something else**: a trait, an import that renames or takes every name, two functions of one
  name in a call, or an `==` that is not the derived one.
- **A file that is compiled but not read**, or a field that α does not read.
- **A getter or a conversion that changes a value.** A method with the name of a field must give that field,
  `case()` the variant held, and `From` into `Event` the same variant and fields.
- **Writing an item in an unknown way.** An item is written through one function, `at_mut`, whose text must be
  exactly the one the analysis holds: it reads no item and moves none. A write inside a set, a sequence or a
  union counts as a read of the whole node.

### 3. Why two values for the unread fields are enough

Fix the event and the values of `F` again. Take two nodes with these values, `t₀` and `t₁`, that differ in
*every* part of every field of `U` that can take two values.

**Lemma 2b (two fillings).** If `step` and `Step` agree on `t₀` and on `t₁`, they agree on every node with
these values of `F`.

*Proof.* By 2a the messages are fixed on both sides, so one agreement settles them. In the next node, a
field of `F` is written with a fixed value or kept, and its value is fixed, so one agreement settles it
too. Take a part `x` of a field of `U`. Each side keeps it or writes a constant:

| `step` | `Step` | Agreement on `t₀` and `t₁` gives |
|---|---|---|
| keeps | keeps | the same on every node |
| writes `c` | writes `d` | `c = d`, so the same on every node |
| keeps | writes `d` | `t₀.x = d` and `t₁.x = d`, which is impossible: `t₀.x ≠ t₁.x` |
| writes `c` | keeps | impossible in the same way |

A part that can take one value only is the same on every node. ∎

One filling would not do. A step that forgets to reset a field agrees with the specification on every node
in which the field already has its reset value.

### 4. The comparisons made

For each arm, the check runs `step` and has `tla-rs` evaluate `Step` on

> every value of the fields in `F` × every event of the arm × both fillings of `U`.

By 2b this decides the arm, and all arms together decide Lemma 2. ∎

`Node` is a full product of its fields' sets, so "every value of `F`" is a finite list that no
reachability argument cuts short. The two fillings come from `ValueDomain::other`. Its values differ from
the first filling's in every part that can take two values.

### 5. An arm with too many values

This applies only to arms that call operators of the specification. An arm without such calls is always
compared as in section 4, and if it has too many values, the check does not pass.

`StartPolling` reads the votes reported by every node. At 50 ballots these take 154³ = 3,652,264 values,
too many for `tla-rs` to evaluate the whole arm on each, with each status and event. When an arm has more
than a million combinations, the check divides the work:

1. `tla-rs` evaluates the operators the arm calls, such as `MaxVoteDec(s)`, on **every** value of the
   fields they read.
2. Values on which all of these operators give the same results, and which agree on the fields the arm
   also reads directly, form a **class**. The arm sees the called fields only through those results, so
   `Step` does the same thing on a whole class. `tla-rs` evaluates the arm once for each class, each value
   of the other fields read and each event. It evaluates it with both fillings, to learn which fields the
   arm keeps.
3. The Rust `step` runs on **every** value of the fields in `F`, every event and both fillings, and is
   compared with the outcome of the value's class.

Only evaluations of `Step` are saved. The Rust is never assumed to respect the classes, and no `step` on a
value of `F` is skipped. An arm that keeps one part of a field and writes another cannot be recorded this
way, and the check stops with an error.

### Overflow and panics

`step` computes with machine integers, the specification with unbounded ones. Every computation in `step`
depends only on the event and on `F`, by 2a. So each that can ever happen did happen during the check,
which compared its result. In a build with overflow checks or debug assertions, `step` may panic where the
checked build went on. A panic inside `step` gives no node and no message. A program that stops then has
crashed, which Lemma 4 covers. A program that catches the panic must keep the node it had.

## Which check establishes what

| Fact | Established by | Where |
|---|---|---|
| `Consistent`, `OutcomeChosen` and `TypeOK` hold in every reachable state, at any size | TLAPS, run by `make check-proofs` | [`SynodProof.tla`](../examples/paxos/paxos_single/proof/SynodProof.tla) |
| The proof has no gap: every step checked, no assumption but those listed | `scripts/proof-gate.py` | [`assumptions.txt`](../examples/paxos/paxos_single/proof/assumptions.txt) |
| The crate's specification is the one proved | `make check-receipts`: the same SHA-256 of each shared module | the crate's receipt and the proof's record |
| The proof's assumptions hold of the crate's constants, and the crate's `Step` is the one proved | by eye: `N ≥ 1`, naturals, `Buggy = FALSE`, and no definition that `SynodPriest` or `SynodCluster` uses is replaced (`X <- Y`) | the report of `make check-receipts`; the crate's configuration |
| Lemma 1 | check `alpha`, for each `p` | `AlphaCheck::init_nodes` |
| α of a decoded value is the value decoded | on every node, event and result compared | `obligation_steps/mod.rs`, `decode` |
| α reads every field of every type, and each getter gives its field | check `obligation_steps`, from the source | `TYPE_FIELDS`, `CoreSource::parse` |
| The source holds nothing that the analysis would misread, and no file is unread | check `obligation_steps` | `CoreSource::parse` |
| An arm of `step` reads no field its arm of `Step` does not | check `obligation_steps` | `StepReads` |
| The fields have the same names and places on both sides | check `obligation_steps` | `StepReads`, `fields_unlike` and `unnamed` |
| Every event belongs to exactly one arm, and `Step` is defined on it | `ultrastate_tla`'s obligations, run by `gen` and again for each receipt | `Obligations::check` |
| Agreement on every value of `F`, every event, both fillings | check `obligation_steps` | `ObligationSteps::run`, `compare_classes` |

The files named last are those of each check crate, such as
[`paxos_single_check`](../examples/paxos/paxos_single/out/paxos_single_check/src).

## What binds the claims to the files

`make check-receipts` shows that the committed files are those that were checked and proved. It compares hashes
and runs no check.

**The source.** The header of each generated file holds the SHA-256 of the code below it, so
`scripts/check-generated.py` finds an edit by hand. Given the generator, the script also generates each crate
again and compares:

| The fresh crate has | Then |
|---|---|
| the same inputs and the same code | the source is what this `gen` writes |
| other inputs | the specification or the model changed since, and the script fails |
| the same inputs and other code | the crate lags behind the generator; the script names the files and passes |

For a crate that lags, only the hashes in the headers show that nobody edited it, and whoever edits a file can
compute its hash again. To learn more, generate the crate again and run its checks. A lagging crate keeps its
guarantee: its receipt names the SHA-256 of the core, and rests on checks of that committed code, not on the
generator.

**The proof.** The record of a proof, `proof/proof.receipt.md`, names the SHA-256 of each file of the proof and of
each module of the specification it reaches. A crate's receipt names the SHA-256 of each module its model reads.
`make check-receipts` calls a crate proved only if both are current and name the same SHA-256 for each module they
share. Hashes cannot show that the crate's constants meet the proof's assumptions. The report prints the two side by
side, and you compare them.

**The receipts.** The last line of each receipt and record holds the SHA-256 of the text above it. This finds an edit
by hand, a bad merge and a truncated file. It does not find someone who edits the text and computes the hash again, as
anyone can. Running the checks again does.

Receipts are not signed. Whether to sign them is each organization's own decision: who holds the keys, which machines
may sign, and who verifies. Each receipt is one file and can be signed as it is.

## What the calling program must do

The theorem speaks of programs that keep these rules. `step` cannot enforce them.

1. **Start** each node `p` at `init_node(p)`, with a different `p` for each node, `0 ≤ p < N`, and store that
   node before its first step.
2. **Change the state only through `step`**, one event at a time, and keep the node it returns.
3. **Deliver only messages that were sent in this execution**, unaltered, and only to the node in their field
   `to`. Loss, delay, duplication and reordering are allowed. Forged or corrupted messages are not, and
   neither are those of another decision or of an earlier cluster. The messages do not say which decision they
   belong to, so the program must.
4. **Store first, and store whole.** Before a message is handed to anyone, the node itself included, and
   before anyone is told or acts on an outcome, store `outcome`, `last_tried`, `prev_bal`, `prev_dec` and
   `next_bal` where a crash cannot reach them. Store the five of one node together: after a crash, either all
   are there or the five stored before. Store in the order of the steps. The node stored is the one `step`
   gave with that message or outcome, or one that later steps made from it without a crash between. A message
   whose node was not stored before a crash must never be handed over after it: store an outbox together with
   the node, or empty it at a restart.
5. **Restart from the last node stored**, never from an older one, with the other fields as
   `Event::forget()` leaves them. A node that lost its stored fields must not return under its old number.
6. **Run each node once.** At most one process runs as `p`. Before `p` starts again, the old process must have
   stopped, or must no longer reach the store or any node.

Local events need no care. The specification allows each of them at any time.

Rule 4 is easy to break. A program that stores `prev_bal`, crashes, and has not yet stored `prev_dec`
restarts with a vote for a decree that it never voted for. Its next `LastVote` reports that, and two nodes
can then decide differently. A run of the committed crate shows it. The rule covers messages to oneself too:
if one waits in a queue that survives the crash, it can report a state that the node has forgotten. The same
holds for an outbox that is written apart from the node.

Rule 4 trusts the disk to return what it has confirmed. Leave damaged, lost and misplaced blocks to the file
system. Where the data matter, use one that checks every block, such as ZFS, on redundant disks. It then finds
a bad block and repairs it from another disk. One disk alone lets it find the damage but not repair it, and an
array without checksums cannot tell which disk is right. Do not switch its syncs off: with `sync=disabled`, ZFS
confirms a sync before the data is on the disk. No file system keeps rule 4 for you, though. It cannot know
that a message has to wait for a sync.

Rule 6 is easy to break where a scheduler replaces nodes it takes for dead. On Kubernetes, deleting a pod by
force while its machine is out of reach can leave the old process running, and a `StatefulSet` then starts
a second one. Delete such a pod only once its machine is known to be off.

## The other examples

The same theorem holds for a crate of Multi-Paxos and of Viewstamped Replication, with its own claims in place of
`Consistent` and `OutcomeChosen`. **For Raft, A is missing**: its specification has no proof at present, so nothing
follows yet for its crate beyond the models explored. The rest of its column is what the theorem will need:

| | Multi-Paxos | Raft | Viewstamped Replication |
|---|---|---|---|
| **A**, the specification is safe | [proof](../examples/paxos/paxos_multi/proof) | none at present | [proof](../examples/vsr/proof) |
| The crate's constants must satisfy | `N ≥ 1`, naturals, `Buggy = FALSE` | `N ≥ 1`, naturals, `Buggy = FALSE` | `N` odd, naturals, `DiskView = TRUE`, `Buggy = FALSE` |
| A restart is the event | `Event::forget()` | `Event::restart()` | `Event::crash()` |
| Stored fields (rule 4) | `outcome`, `last_tried`, `next_bal`, `prev_bal`, `prev_dec` | `current_term`, `voted_for`, `log` | `view`, `nonce` |
| An outcome (rules 3 and 4) | a decree in the ledger, under its number | an entry that `commit_index` passes | an operation that `commit` passes |

**Lemmas 1 to 3 need no change.** Lemmas 1 and 2 speak of any specification that `gen` accepts, and each
example's check crate runs the same two checks, `alpha` and `obligation_steps`. Lemma 3 is the theorem
`TypesHold` of each proof; for Raft it is open.

**Lemma 4 needs one fact about the restart event:** the node it gives, and the messages it sends, depend only
on the node's number and its stored fields. The specifications show it. `Forget` and `Restart` keep the
stored fields, give each other field one value and send nothing. `Crash` keeps `view`, adds 1 to `nonce`, gives
each other field one value, and sends a `Recovery` message with the new `nonce`. So the proof of Lemma 4
holds with that event in place of the Synod's `Forget`.

**Outcomes reported earlier** are covered by the history variables. Raft's `applied` and Viewstamped
Replication's `committed` record what servers and replicas applied or committed, and never lose an entry. The
claims speak of these records, so they also cover what a node has reported and then lost in a crash. In
Multi-Paxos no arm of `Step` changes an `outcome` that is not `NoDecree`, as in the Synod.

The [rules for the calling program](#what-the-calling-program-must-do) apply with the fields and the event of the
table. Viewstamped Replication adds two points to rule 5:

- **The restart is a step.** Build a node from the stored `view` and `nonce` and the other fields of
  `init_node(p)`, and call `step` with `Event::crash()` on it. Then store and send as rule 4 says: the node's
  `Recovery` messages are what brings it back.
- **The number of crashes is bounded.** Past `MaxNonce` crashes, or for a replica outside `FirstFaulty` to
  `LastFaulty`, `Event::crash()` changes nothing. Such a replica must not return. The committed crate allows
  one crash each of replicas 1 and 2, and none of replica 0.

### Beside Raft's core

Duplicate requests, safe reads and the handover of leadership have [crates of their own](../examples/raft). The same
theorem holds for each, with its own claims:

| | `raft_sessions` | `raft_reads` | `raft_transfer` |
|---|---|---|---|
| **A**, the specification is safe | [proof](../examples/raft/raft_sessions/proof) | [proof](../examples/raft/raft_reads/proof) | [proof](../examples/raft/raft_transfer/proof) |
| The crate's constants must satisfy | `N ≥ 1`, naturals, `Buggy = FALSE` | `N ≥ 1`, naturals, `Buggy = FALSE` | `N ≥ 1`, naturals, `Buggy = FALSE` |
| A restart is the event | `Event::restart()` | `Event::restart()` | `Event::restart()` |
| Stored fields (rule 4) | none; a saved state is a `Snapshot` the server sends itself | none | none |
| An outcome (rules 3 and 4) | an entry for which `run` is true | a confirmed read | a server told to stand |
| Relies on the core for | one command at each index, for every claim | four promises, for `ReadsAreFresh` alone | nothing |
| Its further rules | [sessions](../examples/raft/raft_sessions/README.md#what-the-calling-program-must-do) | [reads](../examples/raft/raft_reads/README.md#what-the-calling-program-must-do) | [transfer](../examples/raft/raft_transfer/README.md#what-the-calling-program-must-do) |

**Lemma 4** holds: `Restart` gives `InitNode(p)`, which depends on the node's number only, and sends nothing.

**What the core must keep.** `raft_sessions` relies on the core's `StateMachineSafety`, which `agreed` in
`RaftSessionsCluster` states, and `ReadsAreFresh` of `raft_reads` on the four promises that `Promised` in `RaftReadsFresh`
states. Neither is proved of the core at present: for the program as a whole they are assumptions. And the program has to carry each report from one crate to the other, as
the further rules say.

## What is trusted

An error in one of these could make the theorem false although every check passes.

- **`tlapm` and its provers**, Z3, Zenon and Isabelle, for **A**.
- **`tla-rs`**, which parses the specification and evaluates `Step` for **B**; and that it and `tlapm`
  understand these modules alike. Its model checking is compared with that of TLC
  [on 32 models](../conformance).
- **The two analyses of reads.** They are programs, tested and reviewed but not proved. The check tests
  both again on 20,000 random nodes for each arm: the arm must give the same result when the unread fields
  are drawn anew, and `step` must agree with `Step` on both draws.
- **α and `decode`.** They are generated with the crate. An α that dropped a field could hide an error
  in it, which is why the fields of every type are compared by name with those in the source.
- **The rest of the check crate**, and `ultrastate_tla`. A check crate that was changed by hand shows nothing.
- **That the source is what `gen` wrote**, where a crate [lags behind the generator](#what-binds-the-claims-to-the-files).
  The checks look for the errors of a generator, not for Rust written to deceive them.
- **That a passing run wrote each receipt and record**, unless you run the checks again. A proof's record names the
  `tla-rs` that the repository pins, not the one that ran: `tla-rs --version` names no commit.
- **`Cargo.toml`** of the generated crate, which the check does not read. It must name no dependency, no build
  script and no other root file than `src/lib.rs`. It is a dozen lines, to be read by eye.
- **`rustc`** and the hardware. The check and the program are separate builds of the same source.
- **This argument.** It is written for people, and no machine has checked it.

## What does not follow

- **That a decision is ever reached.** Only safety is proved.
- **Anything about a crate that was not checked.** A crate for 5 nodes needs its own run. The proof in
  TLAPS does not need to be repeated.
- **Anything past a crate's bounds.** A crate stops at its largest ballot, term, view and log length. The
  proof covers every bound, but not a program that works around one.
- **That the specification is what you want.** [Its departures from the
  paper](../examples/paxos/paxos_single/paper/README.md) are listed.

## Attempts to break it

A check that passes shows little until it has been seen to fail. These errors were planted by hand in a
crate for 3 nodes, 50 ballots and 2 decrees, whose cluster has far too many states to explore. Unchanged,
the crate passes in about 2 minutes on 14 threads: 24,395,542 pairs compared with `Step`, and 350,617,344
more for `StartPolling`.

| Planted in the Rust | Caught by |
|---|---|
| `NextBallot` goes wrong in one rare state, by reading fields it should not | the reads: "`NextBallot` of step reads last_tried, and that of Step does not". **Every pair compared agreed** |
| `TryNewBallot` forgets to clear `quorum` | the second filling. The first agreed |
| The greatest vote is wrong for one table of votes in 3,652,264 | the run over every value of `F`, and the reads. **Every other pair agreed** |
| `LastVote` leaves one part of a vote as it was | the reads, and the first filling |

The first and third show why both halves are needed. Without the analysis of reads, or without running
`step` on every value, these two errors pass.

`crates/ultrastate_codegen/tests/types/check_crate/check_crate_fixtures_pairs.rs` keeps such cases as
tests, on smaller specifications.

## Repeating it

```sh
# What is current: compares hashes, runs no check
make check-receipts

# A: the proofs about every specification; those of the four protocols took 14 minutes on 16 cores.
# Without --all, as in make check-proofs, only those without a current record.
TLA_RS=/path/to/tla-rs scripts/proof-gate.py --all

# B: the committed crate against the specification, seconds
cargo run --release -p paxos_single_check -- alpha
cargo run --release -p paxos_single_check -- obligation_steps

# The source is what gen writes. Without ULTRASTATE_GENERATOR, the script checks only the hashes in the headers.
cargo build --release -p ultrastate_codegen --bin gen
ULTRASTATE_GENERATOR=target/release/gen scripts/check-generated.py examples/paxos/paxos_single
```

For another size, write a configuration with your `N`, `MaxBallot` and `MaxDecree`, generate the crate and
its check crate from it, and run the same two checks on them.
