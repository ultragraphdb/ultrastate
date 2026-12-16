## Context

`add-core-generation` generated Rust from Lean. Its Lean pipeline was removed on 2026-12-11:
proof automation had no memory bound, and protocol engineers do not write Lean. This change
replaces it with TLA+, the language those engineers use, and reuses what carried over
(`carried-over.md`): the explorer `ultrastate_sweep`, the requirements on generated Rust, and the
examples' method.

The design was drafted and tested in `openspec/notes/2026-12-11-design.md`, which holds the
evidence for every decision below. The generator's code style is in
`openspec/notes/2026-12-13-generator-code-style.md`, and the measurements are in
`openspec/notes/2026-12-11-checker-evaluation-data.md`. The spike that tested the premise, removed
once the generator replaced it, is in the repository's history at `ad8360c`, in
`openspec/changes/add-tla-generation/spike/`:
- `gen2`, the generator;
- the harness, the Synod cluster with its checks;
- the bug-control core.

What the spike established, at 3 priests, ballots 0–1 and decrees 0–1:
- **The checker:** `tla-rs` agrees with TLC on 15 models and checks the Synod cluster in
  6 min 38 s, with memory growing in proportion to its states.
- **The library:** `tla-rs`'s public API reads the spec's types and applies `Step` to values built
  in Rust, at 1.8 µs a call.
- **The obligations:** checked over the fields each arm reads, they finish in 13 s at 5 priests
  and 4 ballots, against 10¹⁸ admitted pairs.
- **The generated priest** matches the spec: equal successor sets on all 3,085,868 states, 86,256
  step pairs agreeing, and both bug controls caught. The compiled cluster explores in 1.3–2 s.

Constraints: stable Rust, edition 2021, the workspace's lints; files under about 400 lines; one
type per module; no allocation on the data path; every check bounded in memory.

## Goals / Non-Goals

**Goals:**
- Generate a protocol core as safe, `no_std` Rust from a `TLA-core` spec, and hold it to the spec
  by step agreement and equal successor sets within declared bounds.
- Check every way a generated step could fail before generating it.
- One Rust toolchain: `tla-rs` as checker, front end and oracle; no JVM.
- Committed generated code that reviewers read as a diff and CI holds fresh.
- Single-decree Paxos end to end, then Multi-Paxos, Viewstamped Replication and Raft.
- Fairness in `ultrastate_sweep`, so a livelock of the generated cluster under fair scheduling is
  found.

**Non-Goals:**
- **Certification:** qualification stays possible, as a property of the design, not a claim.
- **The runtime shell:** I/O, timers, threads and wire serialization are not generated.
- **Hierarchical states:** generated cores are flat; `ultrastate_statechart` stays for machines
  declared in Rust.
- **The papers' extensions:** membership changes, log compaction and the papers' optimizations.
- **Unbounded proofs of the generated code:** above the bounds, correctness rests on the
  generator's construction.

## Decisions

**D1 Plain TLA+ as the input, not Quint.** It is what industry and the existing proofs use, every
measured tool reads it, and the Synod priest is written in it. Quint offers a typed,
programmer-friendly syntax, but it has fewer published specs and no TLAPS path.

**D2 Front end: `tla-rs`'s loader and resolved tree.** They give the types of `Node` and `Event`
directly, with SANY's level checks. Alternatives:
- a parser of our own: duplicated work, a second semantics;
- tlx's `tlx_sema`: it loads from files only, and its library path is 179k lines.

**D3 Oracle: `tla-rs`'s evaluator,** applying `Step` directly: its body is evaluated in its own
frame with the arguments bound to the first slots, as `tla-rs` calls an operator. One model then
serves `Step`, `InitNode`, `Init` and `Next`. A wrapper module (`VARIABLES s, e`,
`OracleStep == Step(s, e)`) would be a second root module, which one model per process refuses,
and its variables would stay unassigned under the cluster's `Next`. The Step tests catch a change
in the slot layout. TLC stays an optional audit through trace validation.

**D4 Checker: `tla-rs`.** It agreed with TLC everywhere, at about TLC's speed, with memory in
proportion to its states. tlx was 3.3× faster on the Synod cluster, but its memory exceeded its
own budget. Three other Rust checkers refused models or miscounted.

**D5 `tla-rs` as a pinned git dependency.** The spike needed no change to it. Vendoring would cut
us off from upstream fixes, so it is the fallback only if upstream stops.

**D6 Flat cores.** A `match` on event over the node's state. TLA+ has no hierarchy to map onto a
generated `statechart!`, and a flat step is what step agreement compares.

**D7 Single-decree Paxos first,** refining Lamport's `Voting`. The spec exists, is checked and
carries a TLAPS-proved abstraction above it. Its departures from the paper are listed in
`examples/paxos/paxos_single/paper/README.md`.

**D8 No port of tlx.** Its speed lives in a compiled tier of about 99k lines with a C compiler at
run time.

**D9 The cluster is generated too.** A `TLA-core` cluster is fixed-size: `net` is a bitset over
`Message`. Generated and explored by `ultrastate_sweep`, it explores in seconds. `tla-rs` checks
the same spec at small bounds, and equal successor sets tie the two. The alternative, the cluster
in plain TLA+ checked by `tla-rs` alone, caps the bounds at what `tla-rs` explores.

**D10 One file to a layer.** The published spec, the node spec and the cluster spec are separate
modules, joined by `EXTENDS` and `INSTANCE … WITH`. No checker reads comments, and the published
spec stays a byte-for-byte copy of its source.

**D11 No generator directives.** Multi-Paxos, Viewstamped Replication and Raft needed none:
Rust names derive from the spec's names (`"view-change"` becomes `ViewChange`), types from the
spec's text, and run settings from `gen`'s command line, which every file header records. A spec
therefore stays plain TLA+, read the same by `tla-rs`, TLC and the generator. Directives return
only when a spec must fix a name or type its text cannot express.

**D12 Two crates, replacing the spike.**
- **`ultrastate_tla`:** loading, the `TLA-core` checker and typing, obligations, the oracle (`Step`
  applied directly, and `Next`) and value equality. Everything that evaluates TLA+.
- **`ultrastate_codegen`:** the printer, the publishing step and the `gen` binary. It depends on
  `ultrastate_tla` for the typed tree only.

The oracle and the printer are then separate code, so a fault must appear in both to pass step
agreement. The alternative, one crate, would make that separation a convention. `gen2.rs` is
reference code: it is rebuilt construct by construct, each construct with its own tests, within
the 400-line rule.

**D13 Two generated crates per example.**
- **`out/<name>/`:** the `no_std` core (node, and with D9 the cluster).
- **`out/<name>_check/`:** a `std` crate generated beside it, holding α and its check, the
  `ultrastate_sweep` model of the cluster, step agreement, the successor-set check, and the
  receipt writer.

The scripted runs replay the paper's scenarios, which the spec does not hold, so they are written
by hand in a third crate beside the example, outside `out/`, which depends on both.

The core then stays free of `tla-rs` and of `std`. The alternative, the checks as `#[cfg(test)]`
in the core, would pull `tla-rs` into the core's dev-dependencies, and would put generated test
code inside the crate that ships.

**D14 Integer sizing: one storage type.** The generator stores every integer in the narrowest
signed type holding the model's integer domains, and computes in `i32`, checked by interval
arithmetic. The integers of all four models lie in `-1..3`, so each stores in `i8`; per-field
widths would save nothing there. They return only for a model whose domains differ in width by
field.

**D15 Committed output, checked by hash.** Generated crates are committed as workspace members, so
their diffs are reviewed, and `make build`, `make test` and the lints cover them. Each file
records its command and content hash. A build-time generator would hide the code from review and
make every build depend on `tla-rs` and the spec.

**D16 Sequences declare their capacity with `BSeq(S, n)`.** A library module `BoundedSeq` defines
`BSeq(S, n) == UNION {[1..k -> S] : k \in 0..n}`, the sequences over `S` of length at most `n`.
The typer recognizes `BSeq` by name and the printer emits an array of `n` elements with a length.
The definition is plain TLA+, so `tla-rs` and TLC check a spec that uses it unchanged. The
canonical module is `crates/ultrastate_tla/tla/BoundedSeq.tla`, which a spec copies into its
`lib/`; the typer refuses a `BSeq` whose body differs from it, so a redefinition cannot change a
generated type. A capacity
in the model configuration would hide a type in the configuration and depend on directives (D11).

**D17 The network numbers finite message types.** `net` stays a bitset over `Message`. The
index of a message is mixed-radix over its fields, each by a dense index of its own type: an
integer by its offset, `BOOLEAN` as 0 and 1, a set over `k` integers as its `k`-bit mask, a function
`[D -> T]` as `|D|` digits of base `|T|`, `BSeq(S, n)` by its length's offset and then base `|S|`,
and a record by its fields. The typer's exact cardinalities size it. All three protocols send
messages that carry a log, a set or a function; restating them as integers would contort the
specs. A message type of more than 2^20 values is refused, since `net` then costs 128 KiB a state.
So is a field that holds a tagged union or a set of other than integers: no protocol sends one.

**D18 Set maps.** `{f(x) : x \in S}` is translated when its result is a bitset: one insertion per
element of `S`. Raft's histories need it.

**D19 The outbox type comes from the spec's text.** `tla-rs`, like TLC, evaluates every constant
definition when it loads a model, and `BSeq(Message, N)` over thousands of messages exhausts
memory there. A model may therefore override `NodeOut` for `tla-rs`; the generator types `NodeOut`
from its definition in the spec and follows every other override. The obligations, which check
each step's outbox against that capacity, establish it; the receipt states that `tla-rs` checked
the override instead.

**D20 The obligations' budget is a `gen` flag.** `--obligation_budget` raises the default of
2*10^8 evaluations for an arm that needs more, such as Multi-Paxos's `LastVote` (6.9*10^8). The
headers and the receipt record the value.

**The subset stays as it is.** The three specs restated, without contortion, what the subset
refuses: an event passed whole to an operator outside a `CASE` on its tag, `SubSeq`, `\o` of
sequences of different capacities, an operator that reads a state variable, and a range other
than a bound's. Each spec's README lists its restatements. Every construct the printer leaves out
is one the conformance checks need not catch.

**D21 The scheduled run takes a third decree.** A core holds its model's constants, so larger
bounds take crates of their own: `scripts/larger-receipt.py` generates them and their bug control
into a folder git ignores, and runs every check of a receipt on them. Only the receipt is
committed, `out/<name>_larger.receipt.md`. The Synod's reachable states, explored by the generated
code alone on 2026-12-16 (an Apple M3 Max, at most 20 GB):

| Priests | Ballots | Decrees | States | Time |
|---|---|---|---|---|
| 3 | 0–1 | 0–1 | 3,085,868 | 0.8 s |
| 3 | 0–1 | 0–2 | 5,152,404 | 1.4 s |
| 4 | 0–1 | 0 | 35,880,356 | 16 s |
| 4 | 0–1 | 0–1 | 76,227,164 | 43 s |
| 3 | 0–2 | 0 | past 20 GB | – |
| 3 | 0–2 | 0–1 | past 20 GB | – |

`tla-rs`'s side of the successor sets sets the limit: about 3,100 states a second on a GitHub
runner, so half an hour for the third decree and seven for a fourth priest.

## What is proved, by construction, checked, and trusted

| Claim | Status | How |
|---|---|---|
| The protocol's safety claims | Proved, or checked within bounds | TLAPS where a proof exists (`Voting` implements `Consensus`); otherwise `tla-rs` within the model's bounds |
| The cluster spec refines the protocol spec | Checked within bounds | `tla-rs`, through the written refinement mapping |
| No generated step fails (out of domain, no witness, outbox overflow) | Checked over every type-admitted state | Obligations (`tla_obligations`), before generation |
| No overflow, negative `%` or out-of-range index in Rust | By construction | Interval sizing, `rem_euclid`, `get`-based reads (`tla_generator`) |
| No `unsafe`, no allocation, no indexing panic | By construction, checked | Crate attributes and lints; the release object's panic check |
| Generated `step` equals `Step` | Checked within bounds | Step agreement on every reachable pair |
| The generated cluster has the spec cluster's behaviours | Checked within bounds | Equal successor sets through an injective α: a bisimulation of the reachable graphs |
| The spec's checked properties hold for the generated cluster | Follows within bounds | From the bisimulation |
| The committed crate is the generator's output | Checked | `make check-generated` |
| `tla-rs` matches TLA+'s semantics | Checked on a sample | The conformance gate against TLC's recorded results |
| The generator above the bounds, `tla-rs`, rustc | Trusted | Generator and oracle are separate implementations of the step, so a fault must appear in both. TLC audits `tla-rs` |

## Evaluation against the Miniature Guide to Critical Thinking

| Element | Where it is met |
|---|---|
| Purpose | *Why* in the proposal: generated cores held to their specification |
| Question | Can a typed, executable subset of TLA+ generate Rust equal to it within bounds, with a Rust toolchain only? Answered yes for the Synod priest |
| Information | `carried-over.md`, the design note's *Evidence* and its data file, the spike, `RELATED_WORK.md` |
| Inferences | The table of what is proved, by construction, checked and trusted |
| Assumptions | `tla-rs` keeps agreeing with TLC beyond the sample; refinement and equivalence are checked within bounds only; the oracle is independent of the printer (D12) |
| Concepts | Two levels of specification, `TLA-core`, the cluster spec, obligations, α, step agreement, successor sets, the conformance gate |
| Implications | One young dependency pinned and gated; specs and library modules in the repository; generated code committed; no JVM |
| Points of view | Protocol engineers (TLA+ only), Rust maintainers (code they read and never edit), auditors (receipt, TLC as reference) |

| Standard | Where it is met |
|---|---|
| Clarity | Each claim names how it is established |
| Accuracy | Each tool choice rests on a measurement in the data file; the spike's numbers were rerun from its code |
| Precision | Counts, times, memory, bounds and budgets are numbers |
| Relevance | Non-goals name what this does not address |
| Depth | Risks with mitigations; the bisimulation argument and its limit |
| Breadth | Five checkers measured; each decision names its alternative |
| Logic | Each stage checks what the one before produced: spec, obligations, generation, agreement, equivalence |
| Fairness | Rejected tools are named with what they refused; TLC stays the reference |

## Risks / Trade-offs

- **[One young tool carries the checks]** `tla-rs` is about a month old, with one main author, and
  is checker, front end and oracle. → The pinned commit, the conformance gate, the generated code
  as a second implementation of every step, and TLC as an audit.
- **[`tla-rs` accepts what TLA+ refuses]** It reads operators whose precedence conflicts, such as
  `A \/ B /\ C` and `a % b + c`, from left to right; SANY refuses both. A spec with one would be
  checked and generated under a reading TLA+ does not give it. → Such expressions carry
  parentheses. SANY (2026.12.16) parses every module of `examples/`, `conformance/` and the crates'
  fixtures; no automatic check repeats that.
- **[Fifteen models are a small sample]** → The gate grows with every spec this repository adds.
- **[`TLA-core` too narrow for real protocols]** → Only the node and cluster specs are restricted.
  The protocol spec stays unrestricted, linked by refinement. The Synod priest fitted.
- **[State explosion at real bounds]** The Synod cluster has 3.1 million states at two ballots. →
  No-op steps left out, compiled exploration (25.4 million states in 230 s), per-example budgets,
  and larger bounds on a schedule. `tla-rs`'s side of the successor-set check (5 min) caps the
  bounds checked by equivalence.
- **[A hand-written refinement mapping hides a mismatch]** → It is reviewed against the paper's
  traceability table, and the paper's deliberate bug must break the refinement.
- **[Abstracted obligations raise false alarms]** → A failure is confirmed jointly before it is
  reported (`tla_obligations`).
- **[Generated code drifts from its spec]** → `make check-generated`, with the regeneration half in
  CI once the generator is a workspace crate.

## Migration Plan

1. The generator and oracle crates replace the spike construct by construct. Its code stays as
   reference until `paxos_single` is regenerated by `ultrastate_codegen` with identical code below
   the headers.
2. The header's `Generator:` line changes from `generate-spike 0.0.0 (gen2)` to the crate's name
   and version. That rewrites every header once, while `make check-generated` confirms the code is
   unchanged.
3. `add-core-generation` stays superseded and is not archived. Its unarchived `ultrastate_sweep`
   delta is replaced by this change's `ultrastate_sweep` spec.
4. Rollback: the generated crates are committed, so removing the generator crates leaves them
   building, only unregenerable.

## Open Questions

- **Per-field integer widths (D14):** whether they are worth the generator's complexity for
  Viewstamped Replication and Raft.
- **Generator directives (D11):** which defaults need overriding first; this is decided by the
  first example that needs one.
- **`tla-rs`'s deadlock check:** it was not among the measurements. It joins the gate before any
  example relies on it.
