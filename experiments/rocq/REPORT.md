# TLA+ to Rocq: report

Status of 2026-12-20, for review. It consolidates `LESSONS.md` (what made
proofs work), `INVENTORY.md` (optimizations by step) and `COMPARISONS.md`
(existing proofs). It follows issue #2.

## The question and the short answer

Can UltraState derive a Rocq safety proof from its TLA+ specification alone,
without writing a TLAPS proof?

- **The translation holds up.** Six specifications translate to Rocq by fixed
  rules, and every translation matches the generated Rust `step` row for row.
- **The proof holds up where the invariant is simple.** One specification,
  raft_transfer, is proved safe for every size, with no proof line written for
  it.
- **Inferring the invariant does not scale.** It works for the two simplest
  specifications and finds nothing useful from the third on.
- **The hybrid is the practical route.** Translate the inductive invariant
  that already exists in the TLAPS proof (a few dozen lines of TLA+), and let
  a generic tactic prove it per transition. Most lemmas then prove in
  seconds. What stays open is the quorum reasoning of Paxos (`Safe`), which
  needs a small library lemma per construct, written once.

So the premise is sound for translation and for the mechanical bulk of the
proof, and it fits distributed protocols, where TLA+ is the natural
specification. It is not "TLA+ alone" for Paxos-class protocols: the inductive
invariant has to be written, and a few construct lemmas with it.

## What was built

One folder per specification under `experiments/rocq/`. The pipeline:

1. **Translate** TLA+ to Rocq by numbered rules (R1 to R20).
2. **Check the translation** against the generated Rust crate: a Rust lister
   prints `step` on a table of nodes and events, Rocq computes the translated
   `Step` on the same table, and the two outputs must be identical.
3. **Find the invariant**, either by a search over the declared types filtered
   by tla-rs (raft only), or by translating the TLAPS invariant (the hybrid).
4. **Prove** one lemma per invariant conjunct and event kind, with one generic
   tactic, every Rocq run capped at 4 GB and 5 minutes.

## Results

| Specification | TLA+ | TLAPS proof | Translation | Checked against Rust | Proof |
|---|---:|---:|---|---|---|
| raft_transfer | 141 | 179 | 123 lines, 10 rules | 1,296 of 1,296 rows | **proved, every size** |
| raft_reads | 251 | 971 | 165 lines, +4 rules | 59,904 of 59,904 | 5 obligations open |
| raft_sessions | 153 | 382 | 136 lines, +2 rules | 1,392 of 1,392 | hybrid: 54 of 75 lemmas |
| paxos_single | 236 | 1,574 | 234 lines, +3 rules | 94,000 sampled rows | hybrid: 310 of 315 lemmas, one written by hand |
| paxos_multi | 323 | 1,870 | 238 lines, +1 rule | 78,800 sampled rows | hybrid: 222 of 270 lemmas; paused in stage 2 |
| vsr | 369 | 3,080 | 160 lines, no new rule | 97,200 sampled rows | not started |

Lines are counted without the shared tactic (110 to 155 lines per
specification, mostly the same text with the specification's names).

### raft_transfer: the end-to-end proof

```
safety : forall N MaxTerm Buggy, 0 <= MaxTerm -> Buggy = false ->
         forall st, Reachable N MaxTerm Buggy st -> EndsWithItsTerm N st /\ StandsWhenReady N st
```

`Print Assumptions safety` lists no axioms. The type-driven search found the
inductive invariant (7 facts, the shape of the TLAPS invariant, including two
facts the specification does not state), and 42 lemmas prove in under 3
seconds each. Effort: 179 hand-written TLAPS lines against 0 hand-written
proof lines (359 generated).

### raft_reads: where inference stops paying

The search found every TLAPS conjunct again, but needed three more shapes,
and Houdini assumed 26 candidates at once; the volume took the memory. After
canonical candidates, frame pruning and three verdicts (proved, failed,
capped), five obligations remain: `TypeOK` on delivery (a tactic gap) and
"a majority was still there" on four events (capped). The invariant itself
is 6 conjuncts of TLA+, against 971 lines of TLAPS proof.

### raft_sessions and paxos_single: past inference

The search found nothing beyond `me = p`. raft_sessions needs "the table is
what the log prefix yields"; Paxos needs `Promise` and `Safe`, nested
quantifiers over votes and quorums. Both were then tried as the hybrid.
Raft work stopped there, as decided, since the Raft example will be reworked.

### paxos_single: the hybrid on Paxos

The TLAPS invariant, written as 21 conjuncts, gives 315 lemmas (21
conjuncts × the initial state and 14 event kinds). Stage 1 assumes only
`TypeOK` and the claim's own conjunct; it took 41 minutes, and was stopped
there for this review, before stage 2 (the full invariant for the open
lemmas).

| Conjuncts | Proved | Open |
|---|---:|---|
| L1–L4, S1, S3, S4 (ledger and slip of paper) | 105 of 105 | none |
| TypeOK, S2, S6, P1, B2, B3, B4, V1 | 107 of 120 | 13, one or two per conjunct, each on the event that changes what the conjunct speaks of |
| B5, V2 | 2 of 30 | all events: two tactic gaps |
| O1, O2 (outcomes are chosen) | 2 of 30 | all events: a missing library lemma |
| S5, B1 (`Safe`) | 2 of 30 | all events: a missing library lemma |

The open lemmas fall into four classes, each with one fix:

1. **Event-specific (13 lemmas).** These need facts beyond the conjunct
   itself, such as "a ballot just tried is above every ballot sent". That is
   what stage 2 is for.
2. **Tactic gaps (28 lemmas, B5 and V2).** Checked on one lemma each.
   B5's assumed conjunct has a nested quantifier
   (`forall t b d, … -> forall t' d', …`), and the instantiation rules match a
   fixed number of arguments, so it was never applied to the two messages in
   the context. V2's goal `exists t, net st' (…)` keeps the new state,
   because the next-state rewrite cannot reach under the binder. Fixes:
   instantiate a universal by unifying its first premise with a hypothesis,
   whatever its arity; and rewrite under binders (`setoid_rewrite`), or pick
   the witness before rewriting. Both are generic, and the first is the price
   of keeping TLA+'s quantifier nesting, which made L3 cheap.
3. **History only grows (28 lemmas, O1 and O2).** `Chosen` says a majority
   voted for the decree; votes are never removed, so every step preserves
   it. The tactic cannot see this through the witness of `MajP` and caps. One
   library lemma, `chosen_mono` (more votes keep a decree chosen), applied
   where the step's votes equation is in the context.
4. **`Safe` (28 lemmas, S5 and B1).** The same witness problem, plus an order
   argument: a new vote is never between `c + 1` and `b - 1`. One library
   lemma, `safe_stable`. This is the step TLAPS also needs dedicated lemmas
   for, and the real test of the approach on Paxos.

Classes 2 to 4 are library lemmas and tactic rules, all independent of this
specification.

**After the fixes** (second pass, 2026-12-21): 310 of the 315 lemmas are
proved, against 218 after stage 1.

| What was done | Effect |
|---|---|
| Instantiation by unification at any arity; rewriting under binders | B5 and V2: 28 lemmas, all proved |
| `chosen_mono`, `safe_stable`, and three step facts derived from `TakeEq` before unfolding (votes only grow, `nextBal` never drops, a new vote is at or above its voter's `nextBal`) | O1, O2, S5, B1: 54 of 56 proved, most in 1 to 25 s; before, they hit the cap |
| Stage 2, the full invariant | 12 of the 13 event-specific lemmas |
| `TypeOK` split into three conjuncts | its message and vote parts proved for the two open events |
| One hand-written lemma | S5 at StartPolling |

**The one hand-written proof.** S5 at StartPolling is the step where the
poller fixes its decree, the core of Paxos safety. It rests on the Paxos
lemma `reports_show_safe` (about 50 lines): a majority of reports, each a
promise for ballot b, shows the decree of the highest reported vote safe at
b, or any decree if none reports a vote. It is the counterpart of
`ReportsShowSafe` in the TLAPS proof. Beneath it sits a library for TLA+'s
`CHOOSE` of a greatest element (about 70 lines), written once for the
construct. The lemma itself is about 25 lines. This is the split the target
foresees: the pipeline carries the constructs, and the protocol's central
argument is written by hand or by an LLM. The driver takes it from
`PaxosLemma.v.in` and never sends it through the tactic.

**Still open, 5 lemmas,** all capped or failed with the full invariant:

| Lemma | What it speaks of |
|---|---|
| `TypeOK` at delivering LastVote and Voted (the node part) | the two messages that change a poller's state; 87 goals after the case split |
| S2 at StartPolling | the reports stay promises once the poller starts polling |
| V1 at SendVoted | a sent Voted matches its vote |
| O1 at Succeed | the outcome a priest writes is chosen |

Each needs either a step fact of its own or a short hand-written lemma like
S5's. None is a new kind of difficulty.

### paxos_multi: the hybrid on Multi-Paxos (paused)

The TLAPS invariant as 30 conjuncts gives 270 lemmas (30 × the initial state
and 8 event kinds). The second-pass fixes were ported first: the two tactic
rules, `chosen_mono` and `safe_stable` per instance, and the step facts, which
Rocq proves over all 8 events by one generic case split. Stage 1 proved 213 of
270; stage 2 had added 9 more (222) when the run was paused on request.

| Conjuncts | Result |
|---|---|
| L1–L6, H1, W1, W2, P1, P2, X1, R1, B2–B4 (15) | all 135 lemmas |
| H2, P4, B1, B5, O2, O3 | 8 of 9 each |
| H3, P3, V1, O1 | 6 or 7 of 9 |
| TypeOK, F1, R2 | initial state only; every event capped |
| V2 | initial state only; every event failed |

The 32 lemmas of TypeOK, F1, R2 and V2 fail on every event, Forget included,
so the cause is the tactic: TypeOK's node part has 11 fields, several of them
functions over decree numbers (split it, as in single-decree Paxos); F1 and R2
are the longest conjuncts, with nested quantifiers over decree numbers and a
three-way disjunction; V2 claims two existentials, one more than the witness
rule handles. The other 16 are event-specific, mostly at LastVote, Propose and
Voted. `paxos_multi/open1.txt` lists the 48 unproved lemmas; the run resumes
on those alone.

## What made it work

Five findings carry most of the weight; `LESSONS.md` has all ten with their
measurements.

1. **One lemma per conjunct and event kind**, as Verdi and CPDT do. A failure
   names the fact and the event; one monolithic lemma left 476 goals and said
   nothing.
2. **A bounded tactic.** `firstorder` and `intuition` searched without bound
   and took the memory. The replacement only takes goals apart along their
   connectives and ends every branch in `lia`, `congruence` or `assumption`.
3. **Instantiation that consumes nothing.** Modus ponens by `specialize`
   re-added the same instance forever; adding the conclusion beside the
   premise took one lemma from over 300 s to 0.05 s.
4. **Volume control.** Every cap traced back to too many hypotheses: too many
   candidates (raft_reads), the full invariant in the context (paxos_single:
   21 conjuncts), fields the goal never mentions. The fixes are canonical
   candidates, frame pruning, and two-stage relevance: assume only the
   claim's own conjunct and `TypeOK` first, the full invariant only for the
   lemmas that fail.
5. **The shape of the TLA+ text matters.** Keeping TLA+'s quantifier nesting
   (each bounded quantifier followed by its range) took L3 of Paxos from
   capped on every event to 0.5 s each. Writing a typing fact as an
   implication instead of a disjunction removed a case split.

## Findings that change the design

- **Translation scales per construct, not per specification.** 20 rules; each
  specification needed 0 to 4 new ones. VSR, the largest, needed none. The
  Rust generator already parses this TLA+, so the translation can be
  generated rather than written (`INVENTORY.md`, C1).
- **The check against Rust is cheap and decisive.** Seconds per table; it
  never found a semantic difference, and it lets every later failure be
  blamed on the proof, not the translation.
- **Inference is the research problem, not the proof.** From the third
  specification on, the inductive invariant has to come from a person. The
  TLAPS invariants already exist and are short.
- **Each construct needs a small library, once:** majorities meet, set
  membership over ranges, modulus, `CHOOSE`, the prefix of decided numbers.
  A few lemmas each, written by hand and reused, like TLAPS's
  `FiniteSetTheorems`.
- **Rocq is compute bound.** Runs take minutes to hours, and the cap is
  wall-clock time, so runs cannot share the machine. Proofs must carry over
  receipts: a lemma runs again only when its text changed (one SHA-256 per
  lemma file plus the Rocq version; only `Qed` is recorded).
- **The receipt logic needs a Rust binary.** The current receipts are Python
  scripts that only UltraState's checkout has. Longshore, proving its own
  code, needs the hashing and records as a binary it can pin.

## Comparison with existing proofs

- **Single-decree Paxos:** Aneris transcribes Lamport's `Paxos.tla` into Coq
  by hand, with about 565 lines of proof. It is the closest comparison: same
  source, same abstraction.
- **Multi-Paxos:** Tulip (SOSP 2026) has 4,148 lines of Rocq protocol proof;
  Grove has a VR-like Multi-Paxos in Coq. No Coq proof transcribes a TLA+
  Multi-Paxos.
- **VR:** no machine-checked proof was found in any prover. UltraState's TLAPS
  proof is probably the first; a Rocq one would be the first in Rocq.

## The shared Rocq library

`lib/` holds what every translation needs, written once: integer ranges and `CHOOSE` (`Ranges.v`), members,
boolean sets and majorities with `majorities_meet` (`Majority.v`), function update (`Update.v`), and the
specification-independent tactic (`Tactic.v`). `lib/README.md` says how a specification uses it.

`paxos_single_lib/` is single-decree Paxos converted to the library: its translation drops its own copies of
those definitions and names them with abbreviations, its tactic file shrinks from 153 to 72 lines and keeps only
Synod's names, and its hand-written lemma loses the `CHOOSE` library and `maj_subset`.

Result: 351 of 360 lemmas (360 because TypeOK comes as three parts). The 7 lemmas open before stay open. Two more
are capped, V1 at BeginBallot and at Voted; the driver from before the library caps on them too, so the cause is
the second-pass tactic, not the library. The first pass proved both with the earlier tactic; the second pass only
reran the lemmas still open, so it never tried them.

`raft_transfer_lib/Safety.v` is the end-to-end raft_transfer proof on the same library, a second and different
user of it: the servers are the library's members, the update is the library's, and the tactic composes the
library's parts with raft_transfer's names (55 lines in place of 111). It compiles in 43 seconds, and Rocq checks
`safety` closed under the global context, as before the library.

Not yet in the library: `chosen_mono`, `safe_stable` and the step facts, which are stated over each
specification's own state record.

## Open items, in order

Decided 2026-12-21:

1. **Multi-Paxos full run**, with the second-pass fixes ported.
2. **The shared Rocq library**, extracted from the experiments: constructs
   (integer ranges as finite sets, majorities, `CHOOSE` of a least or greatest
   element, function update, sequences), the generic tactic with its
   specification names generated from the translation, and protocol-family
   lemmas (monotone history, quorum safety, step facts). It is a prerequisite
   of the Rocq records in `add-receipt-binary`, whose key holds every library
   file's SHA-256.
3. **UltraState's tools for external crates** (`generate-for-another-repository`)
   and **the receipt binary** (`add-receipt-binary`).
4. **TCP deadlines in Longshore**, the first external check: a small TLA+
   specification whose slot bound (65,536) only a proof covers.
5. **VSR**, on the shared library.
6. The five open Paxos lemmas, and generating the translation itself, alongside.
7. **The simulator in the verification stage** (next design stage).

## Decisions taken

- **The target is two routes, combined.** For distributed protocols, where
  TLA+ shines, the TLA+ specification with its inductive invariant generates
  the Rocq proof (the hybrid). Regular algorithms get Rocq written by hand or
  by an LLM. Larger systems would combine the two: a protocol proved through
  TLA+ and the algorithms it calls proved in Rocq, composed in one Rocq
  development.
- **TLAPS goes away eventually.** The hybrid needs only the inductive
  invariant, which is plain TLA+ (`Promise`, `Safe` and the conjuncts), not
  the TLAPS proof around it. The invariant stays as a module beside the
  specification, checked by tla-rs on small models for being inductive; the
  Rocq proof replaces the TLAPS proof modules, which can then be retired.
- **The receipt binary becomes its own OpenSpec change.**
- **This assessment is posted on issue #2.**
