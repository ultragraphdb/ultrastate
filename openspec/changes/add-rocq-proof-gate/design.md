## Context

The experiment took six specifications through the pipeline: translate, compare, find the invariant, prove one lemma per
conjunct and kind of event, assemble. `raft_transfer` is proved for every size; single-decree Paxos stands at 351 of 360
lemmas. Its notes (`LESSONS.md`, `INVENTORY.md`, `REPORT.md`) name what worked, with measurements. This design rests on
them and cites them as L (lesson) and I (inventory entry).

`ultrastate_tla` already gives a generator what it needs. `TlaModule::read` resolves a specification through `tla-rs`
without a configuration, so `N` stays `N`. `ClusterShape` reads `Init`, `Next`, the action, the network and the history
variables of a cluster, and refuses another shape with its place in the source. The oracle evaluates `Step` and `Next`.

## Goals / Non-Goals

**Goals:**
- From specification and invariant to a recorded proof without a hand-written line of Rocq where the tactic suffices.
- A record means: this theorem, about this translation, which agrees with this specification on every case compared.
- Nothing is recorded that Rocq did not accept, or that rests on an unlisted axiom or an unfinished proof.
- An unchanged lemma never runs again, and a changed conjunct reruns only the lemmas that rest on it.
- Every run of Rocq is capped, and a gate that ends for any reason leaves no Rocq process behind.

**Non-Goals:**
- Finding invariants.
- A proof that the translation is right at every size (D6).
- Every construct of TLA+. A construct without a rule is refused, by name and place.

## Decisions

### D1 What is trusted

| Part | Trusted | Why not, or what checks it |
|---|---|---|
| `tla-rs`, Rocq's kernel | yes | the conformance gate compares `tla-rs` with TLC |
| the values in the cases (D5) and the gate's statements (D8) | yes | planted errors; kept small |
| the translation `Spec.v` | no | compared with the specification (D5) |
| the executable form `Exec.v` | no | Rocq proves it equivalent to `Spec.v` |
| the invariant, the tactic, the lemmas, hand-written files | no | an error makes a proof fail, never a false theorem pass |

The last row matters for the generator: only `Spec.v` must be right, so everything else may be written in the shape the
tactic needs.

### D2 The files of a proof

Beside a specification's `spec/`:

```
rocq/<Name>Invariant.tla      by hand: the inductive invariant, and the ASSUMEs on the constants
rocq/proof.txt                by hand: the invariant's name, the properties, the configurations to compare at
rocq/Facts.v                  by hand, optional: lemmas of this protocol and tactics that use them
rocq/hand/<Lemma>.v           by hand, optional: proves a lemma in the place of the generated attempts
rocq/out/Spec.v               the translation: constants, types, Step, Init, Next, assumptions, properties
rocq/out/Exec.v               the executable form, with its proofs of equivalence
rocq/out/inv/<Conjunct>.v     one conjunct of the invariant
rocq/out/Terms.v              the definitions only the invariant uses, and a step without its guard
rocq/out/Crush.v              the shared tactic with this specification's names
rocq/out/Inv.v                the whole invariant
rocq/out/attempt<n>/<Lemma>.v the attempts at one lemma
rocq/out/Safety.v             the theorem, from the lemmas
rocq/rocq.receipt.md               the record
```

`out/` belongs to the generator, which replaces it as a whole and touches nothing outside it; `rocq_gen --check` compares it
without writing, as `check-generated.py` does for the Rust. The experiment copied the translation into every lemma file.
Here all import one `Spec.v`, so the text compared is the text proved.

The invariant gets a module of its own because `Inv` stands in the TLAPS proof modules today, which extend `TLAPS` and will
go. Existing modules stay as they are, and the Rocq files get a folder beside `proof/`, not in it: a TLAPS record names every
`.tla` file below `proof/`, and that folder can later be removed as a whole.

### D3 The translation

The rules, one per construct, stand in `rocq/README.md` and in the generator, one module per rule. A range stays an expression: `0..MaxTerm` becomes `0 <= x <= MaxTerm`. A construct without a rule stops the generator
with its name and place, and nothing is written. Names that Rocq reserves are renamed as the Rust generator renames them
(`at_value`).

`Spec.v` follows the specification as closely as the rules allow, and holds two shapes:

- *a cluster*, read by `ClusterShape`: nodes, the network, history variables, `Next` by local events and deliveries;
- *a single machine*, a `Step` without a cluster, where `Next` is a step by any event. Longshore's deadline table has this
  shape.

Every bound is stated as the assumptions on constants permit, never as a number from a configuration.

### D4 Text made for the tactic

What decided in the experiment whether a lemma proved in a second or hit the cap was the shape of the text. The generator
writes it in the shape that worked:

- one lemma per conjunct and kind of event, with a kind for each type of message rather than one for delivery (L2, I 4.14);
- the invariant split at `/\` through definitions, `\A` and the right of `=>`, `TypeOK` by variable (I 4.24);
- a guard on a message's tag as a quantifier over that constructor (C5), and quantifiers nested as in TLA+ (I 4.15);
- typing facts as implications (I 4.16), one next-state equation per variable (I 4.3), a step without its guard against
  stuttering (I 4.13), library definitions folded;
- in the tactic, the names it needs from the specification: constructors, facts, definitions to unfold (C1).

Rocq proves each reshaped form from `Spec.v`, or the theorem would not follow.

**Attempts.** The first assumes `TypeOK` and the conjunct itself, the second the whole invariant (I 4.12). The middle stage
of the experiment proved none of six (I 4.25) and is left out. Both conclude the same, and assume
nothing of the state but conjuncts of the invariant, so `Safety.v` uses a lemma without knowing which attempt proved it.
That the invariant implies a property is a lemma as well, `P_<Property>`, with one attempt from the whole invariant.

**By hand.** `hand/<Lemma>.v` replaces the attempts of that lemma and must conclude the same. `Facts.v` holds what
belongs to the protocol, such as `chosen_mono` for Paxos (I 4.22, 4.26). It imports `Spec` and `Terms`, and defines the three
hooks that `Crush.v` calls: `facts_first` before a step is unfolded, `facts_known` while facts are collected, and
`facts_close` on a goal. Without `Facts.v` the hooks do nothing. A file in `hand/` that names no generated lemma is
refused, so that a renamed conjunct cannot leave one behind unnoticed.

**The invariant first on small models.** Before anything is written, `tla-rs` checks at the configurations of `proof.txt`
that the initial states satisfy the invariant and that no compared step from a state satisfying it breaks a conjunct (C2,
C3). A false conjunct then costs seconds and is named with its state, instead of a run in which it looks like a gap in the
tactic.

### D5 The comparison

`rocq_gen --cases DIR` has `tla-rs` evaluate the specification at each configuration and writes the results as Rocq files,
with a lemma that a Boolean function over them is true, proved by computation. It compares

- `InitNode` for every node;
- `Step` on pairs of node and event: all of them up to a limit, else a seeded sample;
- `Init`: that the specification's initial states are the translation's;
- `Next`: for each chosen state, that both sides give the same set of successors, with the network and each history variable;
- the assumptions on constants and each property: their truth values.

The expected values come from `tla-rs`. Of the translation the cases use names only, never its expressions, so an error in a
rule cannot shape them.

**Prop and computation.** `Spec.v` states sets and `Next` as propositions, which Rocq cannot compute. `Exec.v` holds the
executable form over states whose sets are lists, and proves for every size that it agrees with `Spec.v`. Both are
generated. The gate states the equivalences itself, so an `Exec.v` that computes something else is refused.

**Equal states.** A field such as `prevVotes` is a function on all integers in Rocq, and on the members alone in TLA+. Rocq's
`=` on such nodes says more than TLA+'s: it can be neither proved nor computed for two functions that agree on every member.
Two rules avoid it. `Take`, which tests `r.node # nodes[p]`, compares nodes field by field over their domains; no lemma needs
that guard. An event that carries a set, such as `StartPolling(q, d)`, ranges over one function for each subset. With them
the equivalence holds for `raft_transfer` and for single-decree Paxos, whose nodes hold functions and whose events hold sets,
by general tactics, in 0.7 and 1.2 seconds and without an axiom.

**Replacements.** Lamport's `Voting` says `\E b \in Ballot` with `Ballot == Nat`, which no enumeration decides. The model
replaces it, `Ballot <-[Voting] MCBallot`, and `tla-rs` evaluates the replacement. The translation takes the same
replacements, and the record names them.

**How many.** Computing costs nothing: 5,000 cases of Paxos' `Step` take 0.04 seconds, the successors of 300 of its states
0.2, comparing them 6. Reading the values costs: 5,000 cases take 6 seconds in lists of 100, and pass the memory cap in one
list. So a case file holds at most 5,000 cases in lists of 100, and names each distinct node once; a successor is written as
what changed. By default a configuration gives at most 40,000 pairs of `Step` and 2,000 states.

**Cases that tell something.** On reachable states every property is true, so one translated as `True` would agree. The
chosen states are therefore reachable ones and changed copies of them, one field, message or history entry altered within
its type. `rocq_gen` refuses to write cases unless

- every arm of `Step` is taken in one case and left untaken in another, and every kind of event has one that leads to a
  successor in a chosen state and one that leads to none; a kind such as Raft's own events is enabled in every state;
- every property is false in one case and true in another; a conjunct that no case shows false by itself is reported;
- every constant has at least two values among the configurations: a 3 written for `N` agrees at `N = 3` alone;
- the assumptions hold at one configuration at least: contradictory ones would prove anything.

The experiment's sample took one branch in 10 of 400 rows, by luck; here the choice aims at what is not yet covered (C4).

*Alternative:* trust the generator, as its rules are fixed. Rejected: a rule can be wrong, and the Rust generator is checked
for the same reason. *Alternative:* compare with the generated Rust, as the experiment did. Rejected: the Rust holds `Step`
alone, and it is one link further from the specification.

### D6 What the comparison shows, and what it does not

At the compared sizes, on the compared cases, the translation is the specification. For other sizes it is evidence and no
proof, as Rocq has no semantics of TLA+ to reason about. What supports it there is that one rule per construct, with no size
in it, wrote the text. The record names the configurations and the numbers of cases, and claims no more.

### D7 A crate of its own

`crates/ultrastate_rocq` depends on `ultrastate_tla` and on `tla-rs`'s resolved tree. It shares no code with the Rust
printer: that one sizes types from a configuration, stores integers in bits and avoids allocation, and none of this has a
counterpart here. The comparison lives in the same crate, in a module tree that does not use the printer of expressions. The
gate stays in `ultrastate_receipts`, whose one dependency is `sha2`, so that checking a record needs neither `tla-rs` nor
Rocq.

### D8 The theorem

For each property of `proof.txt` the gate writes a probe that states

```
Check (<Property>_safe : forall C : Constants, Assumptions ->
         forall st, Reachable Init Next st -> <Property> st).
Print Assumptions <Property>_safe.
```

with `Assumptions`, `Init`, `Next` and the properties of the compared `Spec.v`, and the shared library's `Reachable`. A
theorem with another hypothesis does not have this type. Lemmas without a theorem are reported as `n of m lemmas`, never as
a proved specification.

### D9 Accepted means closed

`rocq compile` exits 0 on a lemma that ends in `Admitted` and on a file that declares an `Axiom`. So the gate runs `Print
Assumptions` on each compiled lemma, on the equivalences, the comparison and the theorem, and accepts only `Closed under the
global context` or axioms listed in `rocq-axioms.txt`, empty by default. *Alternative:* search the text for `Admitted`.
Rejected: comments, notations and the library would defeat it.

### D10 The record, and what runs again

The record is `rocq.receipt.md`, in the format of the other records, sealed. It names Rocq's version, `tla-rs`'s, the
axioms and `conformance/refused/rocq.txt`, and by SHA-256 every file of the shared library and of three kinds of claims:

- *the comparison:* the TLA+ modules and configurations, `proof.txt`, `Spec.v`, `Exec.v`, and the numbers of cases. The case
  files themselves are large, stay in the build folder, and are not named;
- *each proved lemma:* its file, and the files of the proof that it rests on, as `rocq dep` lists them;
- *the theorem:* `Safety.v` and what it rests on.

A claim is known, and does not run, while what it names and the library are unchanged. Every file of the library counts,
whether a lemma uses it or not: that costs reruns when the library changes, and no change below a lemma can go unnoticed. A changed conjunct so reruns its own lemmas and the
second attempts, not the first attempts of the others. A change to the specification that leaves `Spec.v` alone reruns the
comparison and no lemma. A lemma that failed or was capped is not recorded, as that is no result (L10). The gate writes a
claim as soon as it is accepted, so an interrupted run keeps what it proved.

A folder with two files of one name, or a file named as one of the library, is refused: `rocq dep` could then point
elsewhere without a change to any file named.

### D11 Caps, and no process left behind

Each `rocq compile` runs in a process group of its own. The gate samples all groups with one `ps` every 200 ms and kills a
group above the memory cap or past the time cap: 4096 MB and 300 s by default, `--memory-mb` and `--seconds`.

Rust's standard library catches no signal, and the crate forbids `unsafe`. So a small `sh` leads each group, starts `rocq`
and waits on a pipe that only the gate holds open. When the gate ends, by Ctrl-C, by an error or by `kill -9`, the pipe
closes and the shell kills its group. *Alternative:* a signal handler. Rejected: it needs a dependency and does not run on
`kill -9`. *Alternative:* `setrlimit`. Rejected: macOS does not enforce `RLIMIT_AS`, and a limit holds for one process.

`--jobs N` defaults to half the cores. The time cap is wall-clock time, so a loaded machine can stop a lemma that proves
alone. The report names the capped lemmas, and `--only NAME...` runs them again.

### D12 The library, the version and other repositories

The library lies in `rocq/lib/`, under the logical name `UltraState`: the experiment's `Ranges`, `Majority`, `Update` and
`Tactic`, and the general parts of a cluster and of its executable form. `rocq-version` pins Rocq in one line, and the gate
stops before running anything when `rocq --version` differs. Compiled files go to `target/rocq/` or `--build DIR`.

`--root DIR` takes the proofs, the version, the axioms, the list and the build folder from another repository. `--library
DIR` names the library there: the folder in the UltraState checkout that the repository pins. The root's `rocq.txt` must be
UltraState's byte for byte, as `scripts/other_root.py` requires of the other lists.

`scripts/rocq-gate.sh` runs the steps in order: `rocq_gen --check`, the cases where the comparison is not current, the gate.

### D13 Planted errors

`conformance/fixtures/rocq/<case>/` holds small proofs that must not pass, and `gate --self-test` runs them. Each is a line
of `conformance/refused/rocq.txt` with the outcome it must have:

- *in the translation:* a guard of `Step` reversed, a history variable not updated, an action missing from `Next`, an
  additional initial state, a property translated as `True`, a number in the place of a constant, an added assumption, an
  `Exec.v` that differs from `Spec.v`, cases of an older specification;
- *in the proofs:* a false lemma, an `Admitted` lemma, an unlisted axiom, a theorem with an additional hypothesis, a lemma
  over the memory cap, one over the time cap.

The list is a file of its own: TLAPS records name `proofs.txt`, and a new line there would make every one of them stale.

### D14 Rocq as the source of the Rust

The next change generates the Rust from the proved Rocq. What this change writes must serve it, so `Spec.v` keeps two
properties:

- *`InitNode`, `Step` and what they use are programs, not propositions:* records, inductives, `Z`, `bool`, lists, `if`,
  `match`, `let`, and functions of the library, each of which can have a counterpart in Rust. `Prop` begins with the states
  of the cluster.
- *each type states its domain:* `NodeOK`, `MessageOK` and `EventOK` give the bounds of every field, from which a generator
  can choose the storage at given sizes, as it does from the TLA+ types today.

The equivalence of that Rust and the Rocq follows the check that exists for TLA+: an oracle evaluates the specification at
small sizes, every arm is compared, planted errors must be caught, and `same-but-constants.py` ties the shipped core to the
checked one. Rocq itself, computing `Step`, is the oracle then.

A specification written in Rocq has the same shape: `rocq/` itself holds `Spec.v`, with `Assumptions`, `Init`, `Next` and
the properties, the invariant, and `Safety.v`; `hand/` holds the lemmas, under names of their own. Its `proof.txt` says
`source rocq` and names the properties; it has no `module` and no `configuration`. The gate checks the theorems as D8 states
them and makes no comparison, as there is nothing to compare with; the record says that the specification is the Rocq text.
A folder that holds a TLA+ module cannot say so.

Without a comparison nothing refuses contradictory assumptions or a `Next` that never steps, and both prove anything. So
`Witness.v` must prove that some constants satisfy the assumptions and that a state other than an initial one is reachable.

## Risks / Trade-offs

- [The generated text proves less than the hand-written] → the generator's first target is `raft_transfer` in the layout
  above, written once by hand and proved; the generator must then reproduce it. For single-decree Paxos, eight lemmas that
  the experiment proved, one for each kind of conjunct, are compared without the full run.
- [The proofs of equivalence in `Exec.v` do not follow a fixed pattern for some specification] → they do for the two targets,
  one of them with functions and sets in its nodes and events. If another resists, its equivalence can be proved by hand in
  `Facts.v`.
- [Rocq computes too slowly for many cases] → `vm_compute`, case files that run as jobs under the caps, a limit on pairs. The
  experiment printed 94,000 rows in eight blocks; computing without printing is cheaper (I 2).
- [Hundreds of small generated files in the repository] → a lemma file is a few lines, as it imports the rest; `out/` is
  marked as generated for GitHub's diffs.
- [Both the translation and the cases misread a name in the same way] → a consistent renaming changes no meaning; an
  inconsistent one disagrees.
- [Wall-clock caps vary with load] → only accepted lemmas are recorded, so a difference costs a rerun, never a wrong record.

## Migration Plan

1. The target by hand on `raft_transfer`, and the measurements.
2. The generator until it reproduces the target; the comparison; the record and the gate.
3. `raft_transfer` from end to end, then the constructs of the other five specifications, compared and not proved.
4. The experiment's branch keeps its scripts as history.

The full run of single-decree Paxos (23.5 minutes in the experiment) needs the user's word and is no part of this change.

## Open Questions

- The runner and `--jobs` in CI, settled with the workflow's first run.
