# TLA+ to Rocq

An experiment, not part of the build: can a Rocq safety proof be derived from a
TLA+ specification of UltraState, without writing TLAPS? It follows issue #2.

Each folder holds one specification:

| Folder | Translation | Checked against the generated Rust | Proof |
|---|---|---|---|
| `raft_transfer` | `RaftTransfer.v` | 1,296 of 1,296 rows | proved at every size: `Safety.v` |
| `raft_reads` | `RaftReads.v` | 59,904 of 59,904 rows | open: the majority step exceeds the cap |
| `raft_sessions` | `RaftSessions.v` | 1,392 of 1,392 rows | TLAPS invariant: 54 of 75 lemmas |
| `paxos_single` | `Synod.v` | 94,000 sampled rows | TLAPS invariant: in progress |
| `paxos_multi` | `Parliament.v` | 78,800 sampled rows | not started |
| `vsr` | `Vsr.v` | 97,200 sampled rows | not started |

- `LESSONS.md`: what made the proofs work where the first drafts failed.
- `INVENTORY.md`: the optimizations found, by pipeline step, and how the steps
  interact.
- `COMPARISONS.md`: existing machine-checked proofs of Paxos and VR to compare
  against.

## The pipeline

1. **Translate** the TLA+ modules to Rocq by numbered rules (R1 to R20, stated
   at the top of each translation).
2. **Check the translation**: `lister/` runs the generated crate's `step`, a
   `Fidelity.v` or `F*.v` file computes the translated `Step` on the same
   nodes and events, and the two tables must be identical.
3. **Find the invariant**: `search/` generates candidates from the declared
   types and filters them with tla-rs (`raft_*` only).
4. **Prove**: one lemma per conjunct and event kind, closed by the generic
   tactic in `Tac.v.in` (`houdini.py` drops refuted candidates; `hybrid.py`
   takes the invariant from the TLAPS proof).

## Rerunning

The scripts name absolute paths on the machine that ran them: the experiment
folder, the generated crates under `examples/`, and a tla-rs binary built from
the pinned commit. Edit those paths first.

- Rocq 9.3.1 (Homebrew: `brew install rocq`).
- Every Rocq and tla-rs run goes through `capped.sh`, which stops it above 4 GB
  of memory or 300 seconds.
- `sample.py` (`paxos_multi`, `vsr`) regenerates the seeded sample:
  `nodes.txt`, `events.txt` and `Sample.v`.
- Example, the check for VSR: `python3 sample.py`, then
  `rocq compile -R . Exp Vsr.v`, `rocq compile -R . Exp Sample.v`, each
  `F*.v` piped through `fmt.py`, and the output compared with
  `lister/target/release/lister nodes.txt events.txt`.
