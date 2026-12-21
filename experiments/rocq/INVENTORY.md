# Inventory of optimizations

What the four translations showed can make the pipeline cheaper or stronger,
by step, then the couplings between steps. Status: **applied** (in the
scripts, with its measurement), **measured** (tried on one case), or
**proposed** (not tried).

The pipeline: (1) translate TLA+ to Rocq, (2) check the translation against
the generated Rust, (3) search candidate invariants and filter them with
tla-rs, (4) Houdini: prove each candidate preserved per event kind, drop the
failures, repeat, (5) assemble the safety theorem.

## By step

### 1. Translation

| Optimization | Status | Effect |
|---|---|---|
| Decidable tests (`=?`, `<?`, `&&`) instead of propositions | applied | the case split is done by computation (`simpl`) |
| One next-state equation per state field | applied | lets the proof drop the fields a goal does not mention (4.3) |
| A tag guard as quantification over one constructor (`forall a b c d, net (Answer a b c d) -> ...`) | applied | instantiation meets only messages of that tag |
| Keep library-backed definitions folded (`Arguments majb zr : simpl never`) | applied | terms stay small; the library lemmas apply to the folded form |
| Generate the translation instead of writing it | proposed | the Rust generator already parses the TLA+ and renames identifiers (`at` → `at_value`); see coupling C1 |

### 2. Check against Rust

| Optimization | Status | Effect |
|---|---|---|
| Exhaustive table where the node space is small | applied | 1,296 to 59,904 rows in seconds |
| Seeded sample where it is not, with branch coverage counted | applied | paxos_single: 400 nodes × 235 events; every guarded branch taken |
| Blocks instead of one table | applied | printing 94,000 rows at once passed 4 GB; eight blocks of 11,750 did not |
| Compare a digest inside Rocq instead of printing | proposed | removes printing, the only cost |
| Aim the sample at uncovered branches | proposed | `Succeed` was taken in 10 of 400 rows; ultrastate_statechart's coverage could steer the sample (C4) |

### 3. Invariant search

| Optimization | Status | Effect |
|---|---|---|
| Shapes from declared types only | applied | 3 shapes for raft_transfer, 3 more for raft_reads |
| Check candidates in parallel | applied | 182 candidates, six at a time, about 8 minutes |
| Canonical form after a surviving equality (`me = p`) | applied | raft_reads: 23 survivors become 12 |
| Existentials last | applied | 3 fewer candidates in the first round; the closer cannot choose witnesses |
| Filter at two model sizes | proposed | removes artefacts of a small model, such as the raft_reads candidate that holds only with one read (C2) |
| Shapes beyond types: fold over a sequence prefix; quorum facts with nested quantifiers | proposed | needed by raft_sessions and paxos_single; this is the open research problem |

### 4. Proof (Houdini over Rocq)

| Optimization | Status | Effect |
|---|---|---|
| 4.1 One lemma per candidate and event kind | applied | small goals; a failure names fact and event |
| 4.2 Bounded closer; no `firstorder`/`intuition` | applied | ended the 8 GB runs |
| 4.3 Frame pruning: drop next-state equations of fields nothing mentions | measured | 36 goals → 18 on the case that still hit the cap |
| 4.4 Instantiation that consumes nothing (`add_once`) | applied | a lemma past 300 s → 0.05 s |
| 4.5 Premise discharge by `assumption` before unfolding | measured | 9.7 s → 5.9 s on one goal; 81% of its time was there |
| 4.6 Three verdicts: proved, failed, capped | applied | a capped lemma no longer drops a true fact |
| 4.7 Never drop the specification's own claims | applied | ends the cascade where dropping TypeOK broke trivial cases |
| 4.8 Six lemmas in parallel under a cap each | applied | a round of 60 lemmas in minutes |
| 4.9 Reuse a proved lemma in the next round when its proof used none of the dropped candidates | proposed | rounds 2 and 3 of raft_reads re-proved about 45 lemmas each |
| 4.10 Instantiate only what the goal can use (relevance) | proposed | the majority step re-saturates a context of 34 hypotheses and hundreds of instances |
| 4.11 Drop a candidate only on a counterexample to induction, found by tla-rs | proposed | separates refuted candidates from tactic gaps (C3) |
| 4.12 Two-stage relevance: own conjunct and `TypeOK` first, the full invariant only for what fails | applied | paxos_single: the one-stage run capped `TypeOK` at 4 GB; stage 1 proved 218 of 315 lemmas in 41 minutes |
| 4.13 The step without its stuttering guard (`TakeEq`) | applied | a stronger lemma that `Take` implies; the guard's disjunction no longer splits every goal |
| 4.14 One event kind per message type, not one for delivery | applied | paxos_single `TypeOK`: the delivery lemma capped; split in five, three proved in 5 to 8 s |
| 4.15 Keep TLA+'s quantifier nesting (a range right after its quantifier) | measured | paxos_single L3: capped on every event → 0.5 s each |
| 4.16 Typing facts as implications, not disjunctions | measured | removed a case split per slot |
| 4.17 Instantiate a universal by unifying its first premise, any arity | proposed | B5's nested quantifier was never applied (28 open lemmas with V2) |
| 4.18 Rewrite under binders, or pick the witness first | proposed | V2's goal kept the new state under `exists t` |
| 4.19 Library lemmas for history variables (`chosen_mono`) and quorum safety (`safe_stable`) | proposed | O1, O2, S5, B1: 56 lemmas open on every event |

### 5. Assembly

| Optimization | Status | Effect |
|---|---|---|
| Pass the lemma's arguments explicitly | applied | `eapply` left existential variables that no later step fixed |

## Couplings between steps

The cheapest fix for a cost in one step often sits in another.

- **C1. Translation ↔ tactic ↔ search.** The tactic is a template over the
  names of state fields, constructors and type predicates; the search reads
  the same names from the TLA+ text. A generator that emits the Rocq
  definitions would emit the tactic's instantiation and the search's type
  table too. All three were adapted by hand for each specification, and each
  hand adaptation cost a failure (the dropped rewrite rule in raft_reads).

- **C2. Search model size ↔ proof cost.** A candidate that holds only at the
  model's size survives the search and costs a round of proofs before
  Houdini drops it. Filtering at a second size (raft_reads has a
  configuration with two reads) moves that cost from Rocq minutes to tla-rs
  seconds.

- **C3. Search checker ↔ Houdini's drop rule.** Rocq cannot tell a false
  candidate from a gap in its tactic. tla-rs can look for a counterexample to
  induction: a state that satisfies the current set and steps out of the
  candidate. Dropping only on such a counterexample would make Houdini sound
  against tactic gaps, and leave the gaps as named obligations.

- **C4. Generated Rust ↔ translation check.** The sample for paxos_single was
  drawn blind and took `Succeed` in 10 of 400 rows. The crate's own coverage
  tooling knows which transitions are rare; the sample could be drawn to cover
  them.

- **C5. Translation shape ↔ proof volume.** Translating a tag guard as a
  constructor, one equation per field, and folded library definitions each
  made a proof step cheaper (fewer instances, prunable splits, smaller
  terms). The translation should be designed for the tactic, not only for
  faithfulness.

- **C6. Canonical form ↔ instantiation volume.** Candidates that differ only
  by an equality the set already holds double the universals the tactic
  instantiates. Canonicalizing in the search output is free; paying for it in
  the proof is what capped 19 lemmas.

- **C7. Existing TLAPS invariants ↔ inference.** Where inference fails
  (raft_sessions, paxos_single), the invariant itself is short TLA+ text:
  6 conjuncts for raft_reads against 971 lines of TLAPS proof. Translating a
  hand-written invariant and leaving only the proof to the machine is a
  hybrid that keeps most of the saving.

## Measured in the second Paxos pass

| # | Optimization | Status | Effect |
|---|---|---|---|
| 4.20 | Instantiation by unification with a message or vote, any arity | applied | B5: 14 lemmas, failed → 0.5 to 88 s |
| 4.21 | Rewrite under binders (`setoid_rewrite`) | applied | V2: 14 lemmas, failed → 8 to 173 s |
| 4.22 | Keep a library predicate folded and apply its monotonicity lemma whole (`chosen_mono`, `safe_stable`) | applied | O1, O2, S5, B1 on Forget: capped → under 2 s |
| 4.23 | Derive the step facts (monotone history, `nextBal`, new vote's ballot) from `TakeEq` before unfolding, so the library lemmas take them by `assumption` | applied | needed by 4.22; folding alone hid the votes from frame pruning, which then dropped the equation the proof needed |
| 4.24 | Split `TypeOK` into its node, message and vote parts | applied | message and vote parts proved at the two capped events; the node part stays open |
| 4.25 | A middle stage between own-conjunct and full invariant: the conjuncts that share a state field with the claim | measured | 0 of 6: the open lemmas need facts from unrelated conjuncts too |
| 4.26 | One hand-written lemma per protocol argument, kept out of the tactic (`HAND` in the driver) | applied | S5 at StartPolling: open → 0.7 s |

Coupling: 4.22 and 4.23 belong together. A folded predicate saves the tactic
from its witness, but takes away what frame pruning needs to keep; facts
derived before unfolding give both.

## Carrying over the receipts

Rocq is compute bound: a full hybrid run takes up to hours of CPU, and the
5-minute cap is wall-clock time, so runs cannot share the machine without
turning proofs into caps. When the pipeline moves into UltraState, a Rocq
proof must therefore run again only when one of its inputs changed, by
design, as the TLAPS proofs already do: `scripts/proof-gate.py` writes a
proof record of SHA-256 hashes, and `make check-receipts` compares it with the
checkout without running a prover.

- **One entry per lemma.** Each lemma file is self-contained text: the
  translation, the invariant's definitions, the tactic and the lemma. Its
  SHA-256, with the Rocq version, is the exact key. A lemma whose key the
  record already holds as proved is not compiled again; changing one
  conjunct or one tactic rule reruns only the lemmas whose text changed.
- **The inputs of the text are recorded too:** the TLA+ modules translated,
  the TLAPS invariant module the conjuncts come from, `Tac.v.in` and the
  driver. They don't decide whether a lemma is skipped (the lemma text does),
  but they let `check-receipts` say which input made a record stale.
- **The faithfulness check gets its own entry:** the translation, the
  sample, the lister and the generated crate's step source. A change in the
  generated Rust reruns the comparison, not the proofs.
- **Only `Qed` is recorded.** A failed or capped lemma is not a result: it is
  retried whenever its text changes or the cap is raised, and a cap is never
  stored as "false" (the lesson from Houdini dropping true candidates).
- **Content hashes only**, never git history or commit ids, and the hash of
  `conformance/refused/proofs.txt` as in the TLAPS records, so a stricter
  gate makes old records stale.
- **Rocq's own `.vo` files are not the cache.** They speed up rebuilds on
  one machine but are not portable across checkouts or CI, and they say
  nothing about which lemmas the record claims.
- **A Rust binary, not scripts.** Today the receipts and proof records are
  written and checked by about 1,200 lines of Python under `scripts/`, which
  only UltraState's own checkout has. A repository like Longshore that proves
  its own code needs the hashing, the record format and the staleness check
  as a binary it can install and pin, like tla-rs. So the record logic
  belongs in a Rust crate with a command-line front end (write a record,
  check a checkout against it, list what is stale and why), used by
  UltraState's own make targets and by external repositories alike. The
  open change `generate-for-another-repository` gives the Python scripts a
  `--root`; that serves the TCP pilot, but the Rocq records should start on
  the Rust implementation, with the TLAPS and crate receipts moving to it.
