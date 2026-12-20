# TLA+ to Rocq: lessons learned

Four specifications of UltraState went through the pipeline TLA+ → Rocq →
check against the generated Rust → invariant search → Houdini over Rocq. Each
folder holds one specification; this note records what we learned, and above
all what made the later runs work where the first drafts failed.

| Specification | Translation | Checked against Rust | Invariant search | Proof |
|---|---|---|---|---|
| raft_transfer | 123 lines, 10 rules | 1,296 of 1,296 rows | 3 shapes find every TLAPS conjunct | proved for every size, 15 s, no axiom |
| raft_reads | 165 lines, +4 rules | 59,904 of 59,904 rows | 3 more shapes find every TLAPS conjunct | see the end of this note |
| raft_sessions | 104 lines, +2 rules | 1,392 of 1,392 rows | 1 candidate; the invariant is out of reach | not tried |
| paxos_single | 156 lines, +3 rules | 94,000 sampled rows | 1 candidate; the invariant is out of reach | not tried |

## What made the second attempts work

The first draft of the raft_transfer proof was one lemma per invariant over
all transitions, closed by `firstorder` and `intuition`. TypeOK alone left 476
goals; the tactics ran past 8 GB or past 5 minutes; and a failure said nothing
about where. Six changes, in the order we found them, turned that into 42
lemmas that each prove in under 3 seconds.

1. **A bounded closer.** `firstorder` and `intuition` search without bound and
   took the memory. The closer that replaced them takes the goal apart along
   its connectives only and ends every branch in an atomic tactic (`lia`,
   `congruence`, `assumption`). It cannot run away.

2. **One lemma per invariant and event kind.** The established practice of
   Verdi and CPDT: small goals, and a failure that names the fact and the
   event. The monolithic lemma became 6 lemmas per fact.

3. **Phases that do not undo each other.** Taking hypotheses apart and
   instantiating universals in one loop never ended: the one destructed what
   the other had just added. Now `cases` takes everything apart first; then
   instantiation runs in rounds of its own, in which nothing is taken apart.

4. **Instantiation that consumes nothing.** The decisive fix. Modus ponens by
   `specialize` replaced the implication with its conclusion, so the check
   "added once already?" never saw the instance and added it again, forever.
   Adding the conclusion as a new hypothesis (`add_once (H HA)`) made a lemma
   that ran past 300 s finish in 0.05 s.

5. **Cheap closers first.** After the case split, many cases contradict the
   step's guard outright; `contradiction` and `congruence` close them before
   any instantiation.

6. **Diagnosis on one goal, not whole runs.** What found each cause was a
   single lemma with `Time` and `Show` between phases, step-by-step tracing,
   and later `Set Ltac Profiling`. Rerunning whole proofs only showed that
   something was slow. The profile also overturned guesses twice: in
   raft_reads the cost was neither saturation nor the majority step, as
   suspected, but premise discharge and a case split on fields the goal never
   mentions.

raft_reads then failed for a different reason: volume. Its first run assumed
26 candidates at once, and 19 of the first 58 lemmas hit the 4 GB cap, even
where the logic was trivial. What brought it down:

7. **Fewer, canonical candidates.** Once `me = p` holds, 11 of 23 candidates
   differ only by writing `nodes[p].me` for `p`. Merging them, and trying
   existentials last, cut 26 to 15. Caps fell from 19 to 1 in the same round.

8. **Frame pruning.** Each history field has its own next-state equation;
   splitting the `if`s of fields the goal never mentions doubled the goals for
   nothing. Dropping those equations first halved the goals (36 to 18) of the
   case that still hit the cap.

9. **Premise discharge by `assumption` first.** 81% of the time went into
   proving premises of 222 implications, each attempt unfolding the type
   predicates over the whole context. Most premises are in the context word
   for word. Trying `assumption` first cut a goal from 9.7 s to 5.9 s.

10. **"Out of resources" is not "false".** Houdini drops a candidate whose
    lemma fails. A capped lemma is unknown, and a tactic gap is no
    counterexample: dropping TypeOK over a gap in the tactic took the typing
    facts from every other lemma, and the trivial cases of the target failed
    in the next round. The specification's own claims are now never dropped;
    a failure there is reported as an open obligation.

## Further lessons

- **Faithfulness first.** Comparing the translated `Step` with the generated
  Rust on every combination (or a large sample) took seconds and settled the
  translation before any proof work. It never failed for a semantic reason,
  but it is the check that lets every later failure be blamed on the proof.

- **Translation rules come per construct, not per specification.** 19 rules
  so far; each new specification needed two to four: set fields, cardinality,
  majorities, sequences, function-valued fields, string enumerations,
  `CHOOSE`. The translation scales.

- **Invariant inference does not scale this way.** Shapes driven by declared
  types found the whole invariant of the two simple specifications, and
  nothing beyond `me = p` for the other two. raft_sessions needs "the table is
  what the log prefix yields"; paxos_single needs `Promise` and `Safe`, with
  nested quantifiers over votes and quorums. That is the hard core of
  invariant inference, and it starts at the third specification.

- **A small model admits false candidates.** One raft_reads candidate holds
  only because the model allows one read; the proof dropped it after paying
  for it. Checking candidates at a second model size would have removed it
  for seconds.

- **Each construct needs a small library.** Majorities, ranges, set
  membership: a few lemmas each, written once, as TLAPS has its
  `FiniteSetTheorems`.

- **Hard bounds everywhere.** Every Rocq and tla-rs run went through a cap of
  4 GB and 5 minutes. It turned runaway tactics into answers within minutes.
  The cap must stop its whole process tree when it is stopped itself, or
  Rocq workers stay behind.

- **Rocq keywords.** `at` is one; the TLA+ field of that name needs renaming,
  as the Rust generator already does (`at_value`).

## raft_reads: result

Not proved. The third run, with canonical candidates, frame pruning and three
verdicts, took 24 minutes and left five obligations: `TypeOK` on delivery (a
tactic gap) and "a majority was still there" on four events (capped by the
majority step). Inference had found every conjunct of the TLAPS invariant;
the proof is what remained open. That result is why the hybrid was tried
next.
