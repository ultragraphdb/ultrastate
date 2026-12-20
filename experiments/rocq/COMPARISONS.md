# Existing machine-checked proofs to compare against

Collected on 2026-12-20 by a web search. **[V]** means the source was opened
and checked; **[S]** means it comes from a search snippet and was not checked.

## Single-decree Paxos

- **Aneris/Trillium** (Timany, Gregersen, Stefanesco, Gondelman, Nieto,
  Birkedal; POPL 2024; arXiv 2109.07863). github.com/logsem/aneris,
  `aneris/examples/consensus/paxos_model.v` and neighbours. [V]
  - A hand transcription of Lamport's `Paxos.tla` into Coq, with invariants
    following `Voting.tla`, and `Theorem paxos_correct` (two chosen values are
    equal).
  - `paxos_adequacy.v` refines an implementation to the model.
  - Size: 749 lines, of which about 180 are specification and 565 proof; the
    implementation proofs add about 2,250.
  - Coq 8.16 to 8.18 with Iris, MIT; nothing says it builds on Rocq 9.
  - **The closest comparison:** same source (a TLA+ Paxos), same abstraction
    (Voting), comparable definition by definition.
- **Tulip's `spaxos`** (Chang, Tassarotti, Kaashoek, Zeldovich; SOSP 2026).
  github.com/mit-pdos/tulip-proof, `src/program_proof/rsm/spaxos_*.v`:
  single-decree Paxos in Go, TLA-style specification, Rocq with Perennial,
  MIT. [V]

## Multi-Paxos

- **Tulip's Multi-Paxos library**: tulip-proof, `src/program_proof/tulip/paxos/`.
  [V]
  - Log-based Multi-Paxos with terms and leader election, crash recovery with
    durable logs, no reconfiguration.
  - Proves consistency of the chosen ledgers.
  - Size: 748 lines of Go, 4,929 of code proof, 4,148 of protocol proof.
  - Rocq with Iris and Perennial, MIT.
- **Grove's `vrsm/paxos`** (Sharma et al., SOSP 2023): epochs and logs, close
  to VR's structure. 492 lines of Go, 5,600 of specification and proof. Coq
  with Perennial, whose default branch has since moved to Lean. [V]
- Not Coq:
  - Chand, Liu, Stoller (FM 2016): TLAPS proofs of Basic Paxos and
    Multi-Paxos. [S]
  - IronRSL: Dafny. [S]
  - Paxos Made EPR: Ivy. [S]
- No Coq proof transcribes a TLA+ Multi-Paxos the way Aneris does for the
  Synod.

## Viewstamped Replication

**No machine-checked proof of VR was found, in Rocq or any other prover**:
the search covered Coq, Rocq, Ivy, TLAPS, Isabelle, Dafny and Verus. The
nearest:

- **Stephen** (Geng et al., arXiv 2611.23811, November 2026): Rocq proofs of
  NOPaxos, whose recovery is a VR-style view change. Code announced, not yet
  released. [V]
- **Verdi Raft** (CPP 2016): Coq, Raft proved linearizable, about 50,000 lines
  of proof for 530 lines of code. [V]
- Specifications without proofs: `Vanlightly/vsr-tlaplus` (TLA+, model
  checked) and `aatxe/vr.pyv` (mypyvy, no inductive invariant). [V]

UltraState's VSR proof (TLAPS) is therefore probably the first machine-checked
safety proof of VR, and a Rocq one would be the first in Rocq.

## Ruled out

- Velisarios: PBFT only. [V]
- Disel: no Paxos. [V]
- Chapar: causal key-value stores. [S]
- "Paxos Consensus, Deconstructed and Abstracted" (ESOP 2018): paper proofs,
  no Coq. [V]
- Adore (PLDI 2022): reconfigurable consensus in Coq, Raft refines it. [S]
