## Context

The experiment proves a protocol with one lemma file per invariant conjunct and event kind: 360 for single-decree Paxos,
270 for Multi-Paxos. Its translations follow fixed rules and were written by hand. Lessons that this design keeps:

- a capped lemma is unknown, not false; recording it as refused once threw away true invariants;
- stopping the driver left Rocq workers running until the cap followed the whole process tree;
- load from other work made the wall-clock cap stop lemmas that prove alone;
- a lemma tried first with few hypotheses, then with the full invariant, proves more and faster.

UltraState already ties generated Rust to its specification: `tla-rs` evaluates the specification, and the check crate
compares. The translation check does the same for Rocq.

## Goals / Non-Goals

**Goals:**
- A record of a Rocq proof means: this theorem, about this translation, which agrees with this TLA+ specification on every
  case compared.
- An unchanged lemma never runs again.
- Nothing is recorded that Rocq did not accept, or that rests on an unlisted axiom or an unfinished proof.
- Every run of Rocq is capped, and a gate that ends for any reason leaves no Rocq process behind.
- It works for another repository, without Python in the gate.

**Non-Goals:**
- Writing translations, invariants, tactics or lemma files.
- A proof that the translation is right at every size (see D3).
- The TLAPS proofs.

## Decisions

### D1 The files of a proof

```
proof/rocq/Spec.v                   the translation: constants, types, Step, Init, Next, the properties
proof/rocq/Exec.v                   the executable form of Init, Next and the properties, proved equivalent
proof/rocq/Cases.v                  generated: what tla-rs finds on small models
proof/rocq/attempt1/<Lemma>.v       the first attempt of each lemma
proof/rocq/attempt2/<Lemma>.v       a later attempt, only where one is written
proof/rocq/Safety.v                 the theorem, from the lemmas
proof/rocq/spec.txt                 the configurations of the cases, the properties and the assumptions on constants
proof/rocq/rocq.receipt.md          the record
```

There is one `Spec.v`, which every other file imports. The experiment copied the translation into each lemma file; then
nothing says that the text compared is the text proved, and no theorem can use the lemmas, as each copy declares types of
its own.

### D2 How the translation is compared

`gen`'s crate gains the binary `rocq_cases <spec folder> <config>... <out>`. It reads the specification as `gen` does, has
`tla-rs` evaluate it at each configuration, and writes `Cases.v`: the cases, the expected results, and a lemma that a
Boolean function over all of them is true, proved by computation in Rocq's kernel. It never reads `Spec.v`, so an error
there cannot shape the cases. It compares

- `InitNode` for every node;
- `Step` on pairs of node and event: all of them while they number at most 200,000, else a seeded sample;
- `Init`: that the specification's initial states are the translation's;
- `Next`: for each chosen cluster state, that both sides give the same set of successors, with the network and every
  history variable;
- each property named in `spec.txt`: its truth value on each chosen state.

The names and shapes in `Cases.v` come from the TLA+ types and the rules of translation: a record is `mk<Name>` with its
fields in order, a tagged union an inductive with one constructor a tag, a string set an inductive, a function an
application compared at every element of its domain. These rules are written down in `rocq/README.md`. A translation that
does not follow them does not compile with its cases, and is refused.

**Prop and computation.** `Spec.v` states sets and `Next` as propositions, which proofs need and Rocq cannot compute.
`Exec.v` gives the executable form, over states whose sets are lists: `init_x`, `next_x : State_x -> list State_x` and one
Boolean function for each property. It also proves, for every size, that they agree with `Init`, `Next` and the properties
of `Spec.v`. The gate writes the statements of these lemmas itself and lets Rocq check them against `Exec.v`, so an
`Exec.v` that computes something else than `Spec.v` states is refused. It needs no trust.

**Cases that tell something.** On reachable states every invariant is true, so an invariant translated as `True` would
agree. So the chosen states are reachable ones and changed copies of them, with one field, message or history entry
altered within its type. `rocq_cases` refuses to write a file unless

- every arm of `Step` and every action of `Next` is taken in one case and not enabled in another;
- every property is false in at least one case and true in another;
- every conjunct of a property that `/\` joins at its top is false in a case in which the others are true, or the file
  names that conjunct, and the gate reports it;
- the configurations give each constant at least two values. A translation with 3 in the place of `N` agrees at `N = 3`
  alone.

*Alternative:* compare with the generated Rust, as the experiment did. Rejected: the Rust core holds `Step` alone, and
the comparison with `tla-rs` has one link less.

*Alternative:* generate the translation and trust the generator. Not instead but as well, in a later change: the check
tells whether the generator is right.

### D3 What the comparison shows, and what it does not

At the compared sizes, on the compared cases, the translation is the specification. For other sizes and cases it is
evidence and no proof: TLA+ has no formal semantics here that Rocq could reason about. An error that shows only from five
nodes on, with three and four compared, would pass. The record therefore names the configurations and the numbers of
cases, says how many pairs of `Step` were left out, and claims no more. Generating the translation from the specification
closes most of this gap, since one rule then covers every size.

### D4 The theorem

The gate writes a probe that states, from the names in `spec.txt`,

```
Check (safety : forall <constants>, <assumptions> -> forall st, Reachable st -> <Property> st).
Print Assumptions safety.
```

where `Reachable` is the shared library's, over `Init` and `Next` of `Spec.v`. The assumptions on the constants, such as
`0 < N` and `Buggy = false`, are the lines of `spec.txt`; the gate prints them in the record beside the specification's
`ASSUME`s for the reader to compare. A theorem with another hypothesis does not have the stated type and is refused.
Lemmas without a theorem are reported as `n of m lemmas`, never as a proved specification.

### D5 Accepted means closed

`rocq compile` exits 0 on a lemma that ends in `Admitted`, or on a file that declares an `Axiom`. So for each compiled
lemma the gate runs `Print Assumptions`, and accepts it only when the output is `Closed under the global context` or names
only axioms listed in `rocq-axioms.txt`, empty by default. The same holds for `Exec.v`, `Cases.v` and the theorem. A
lemma's name is its file's name. *Alternative:* search the text for `Admitted`. Rejected: comments, notations and the
library would defeat it.

### D6 The record

`rocq.receipt.md`, in the format of the other records, names by SHA-256 each module and configuration of the TLA+
specification, `Spec.v`, `Exec.v`, `Cases.v`, `Safety.v`, `spec.txt`, each file of the shared library, each proved lemma,
`rocq-axioms.txt` and `conformance/refused/rocq.txt`, and the versions of Rocq and `tla-rs`. It ends in the sealing line.

A lemma is known, and does not run, when the record holds one of its attempts with its current hash and `Spec.v`, the
library, the axioms, the list and Rocq's version are unchanged. Every library file counts, whether a lemma imports it or
not: that costs reruns when the library changes, and no change below a lemma can leave it recorded as proved. A change to
the TLA+ specification alone reruns the comparison and no lemma, as the lemmas are about `Spec.v`.

The record states the specification as proved only when the comparison, `Exec.v`, every lemma the theorem uses and the
theorem are all current. The lines of accepted lemmas are written as they come, so an interrupted run keeps them.

### D7 Attempts

A lemma is a file name; its attempts are the folders `attempt<n>` in numeric order. The gate stops at the first that Rocq
accepts, and records that one. The gate need not know what an attempt contains.

### D8 Caps, and no process left behind

Each `rocq compile` runs in a process group of its own. The gate samples all groups with one `ps` every 200 ms and kills a
group above the memory cap or past the time cap: 4096 MB and 300 s by default, `--memory-mb` and `--seconds`.

Rust's standard library catches no signal, and the crate forbids `unsafe`. So a small `sh` leads each group, starts
`rocq` and waits on a pipe that only the gate holds open. When the gate ends, by Ctrl-C, by an error or by `kill -9`, the
pipe closes and the shell kills its group. *Alternative:* a signal handler. Rejected: it needs a dependency, and does not
run on `kill -9`. *Alternative:* `setrlimit`. Rejected: macOS does not enforce `RLIMIT_AS`, and a limit holds for one
process, not for a group.

`--jobs N` defaults to half the cores. The time cap is wall-clock time, so a loaded machine can stop a lemma that proves
alone. The report names the capped lemmas, and `--only NAME...` runs them again.

### D9 A command of `ultrastate_receipts`

The gate skips and records through the record code, so it is a command of the same binary, in a module tree of its own
(`src/types/gate/`), and another repository installs one binary. `rocq_cases` needs `tla-rs` and stays in the generator's
crate, so the receipt binary keeps its one dependency. The gate does not run `rocq_cases`: it compares the hashes of the
specification that `Cases.v` names with the checkout, and refuses an outdated or edited file.

### D10 The library, the version and other repositories

The library lies in `rocq/lib/`, under the logical name `UltraState`. `rocq-version` at the root pins Rocq in one line,
and the gate exits before running anything when `rocq --version` differs. Compiled files go to `target/rocq/` or
`--build DIR`, never beside a source.

`--root DIR` takes the proofs, the version, the axioms, the list and the build folder from another repository. `--library
DIR` names the library there: the folder in the UltraState checkout that the repository pins for the generator and the
scripts. `check --root` reports a record as stale, with the reason, when it finds no library to compare. The root's
`rocq.txt` must be UltraState's byte for byte, as `scripts/other_root.py` requires of the other lists.

### D11 Planted errors

`conformance/fixtures/rocq/<case>/` holds small proofs that the gate must not pass, and `gate --self-test` runs them. Each
is a line of `conformance/refused/rocq.txt` with the outcome it must have:

- *in the translation:* a guard of `Step` reversed, a history variable not updated, an action missing from `Next`, an
  additional initial state, an invariant translated as `True`, a number in the place of a constant, an `Exec.v` that
  differs from `Spec.v`, a `Cases.v` of an older specification;
- *in the proofs:* a false lemma, an `Admitted` lemma, an unlisted axiom, a theorem with an additional hypothesis, a
  lemma over the memory cap, one over the time cap.

The list is a file of its own: TLAPS records name `proofs.txt`, and a new line there would make every one of them stale.

## Risks / Trade-offs

- [`Exec.v` is work for each specification, and its lemmas may be hard] → the shared library gives the general part, for
  sets as lists and for a cluster of nodes and messages; `raft_transfer` comes first and shows what remains.
- [Rocq computes too slowly for many cases] → `vm_compute`, `Cases.v` split into files that run as jobs under the caps, and
  the limit on pairs. Measured on `raft_transfer` before the format is fixed.
- [The rules of translation are read differently by the translator and by `rocq_cases`] → the file then does not compile
  or disagrees; it cannot agree by mistake, as the expected values are `tla-rs`'s.
- [`tla-rs` has an error] → it would mislead this check as it would the Rust's; the conformance gate compares it with TLC.
- [Wall-clock caps vary with load] → only accepted lemmas are recorded, so a difference costs a rerun, never a wrong record.

## Migration Plan

1. The library, the record, the gate and the comparison, tested on fixtures and with a stand-in for Rocq.
2. `raft_transfer`: `Spec.v` from the experiment, `Exec.v`, the cases, the theorem, the record. Its Rocq run takes 43 s in
   the experiment.
3. Single-decree Paxos stays in the experiment: 9 of its 360 lemmas are open, and the run takes 23.5 minutes. Moving it is
   a decision of its own.
4. The experiment's branch keeps `hybrid.py` and `capped.sh` as history.

## Open Questions

- The number of cases and the sizes that Rocq computes in reasonable time; settled by the measurement on `raft_transfer`.
- The runner and `--jobs` in CI, settled with the workflow's first run.
