## Context

`SynodCluster` maps each priest's `nextBal` and cast votes onto `Voting`'s variables. `tla-rs`
checks that mapping on all 3,085,868 reachable states of one model. The proofs replace "in this
model" with "for all constants that satisfy the stated assumptions".

What the repository and the published proofs hold, read on 2026-12-16:

| Source | What it offers | What it lacks |
|---|---|---|
| `spec/lib/Voting.tla` (ours, from `tlaplus/Examples`) | The definitions and theorem statements | Proofs of `AllSafeAtZero`, `ChoosableThm`, `ShowsSafety`, `VotesSafeImpliesConsistency`, `Invariance` and the refinement of `Consensus` |
| `PaxosHowToWinATuringAward/Voting_proof.tla` (`tlaplus/Examples`) | `AllSafeAtZero`, `ChoosableThm` and `ShowsSafety` proved over the same definitions | `Invariance` and the refinement. Its header names the missing lemma, `SafeAtMonotone` |
| `byzpaxos/VoteProof.tla` (`tlaplus/Examples`) | A complete proof of a voting algorithm, including its refinement of `Consensus` | It defines `SafeAt` recursively and more weakly, so its proof does not transfer as it stands |
| `examples/paxos/Paxos.tla` (`tlaplus/tlapm`) | A complete proof of message-passing Paxos: `SafeAtStable`, the invariant, consistency, the refinement of `Consensus` | Crashes, separate send steps, and a step function over one node |

Its `SafeAt` has the form of ours, so `SafeAtStable` is the pattern for the missing lemma.

**`Voting`'s invariant is inductive on small models.** `tla-rs` started from every state that
satisfies `Inv` and found that each step leads to another such state, with at most one value
chosen:

| Acceptors | Ballots | Values | States satisfying `Inv` | Transitions | Result |
|---|---|---|---|---|---|
| 3 | 2 | 2 | 2,771 | 13,005 | Inductive |
| 4 | 2 | 2 | 25,911 | 141,132 | Inductive |
| 3 | 3 | 2 | not finished in 300 s | – | No result |

So the proof should need no stronger invariant for `Voting`. The cluster's invariant does not
exist yet; finding it is the main work of this change.

## Goals / Non-Goals

**Goals:**
- Prove `Voting` safe for every cluster size.
- Prove that `SynodCluster` refines `Voting`, and that two written outcomes are equal, for every
  `N`, `MaxBallot` and `MaxDecree`.
- Recheck the proofs automatically, and refuse an incomplete one.
- State every assumption where a reader of the claim sees it.

**Non-Goals:**
- **Proofs of the Rust.** A crate is generated from one model and checked against it within that
  model's bounds. These proofs alone add no claim about a crate. The change `agree-on-every-node`
  shows when they carry over to one, in `docs/PROOF_TRANSFER.md`.
- **Liveness:** no proof shows that a value is ever chosen.
- **Multi-Paxos, Viewstamped Replication and Raft:** decided after the Synod (D7).
- **Changes to a specification** to make a proof easier.

## Decisions

**D1 TLAPS, not another prover.** It reads the specifications as they are, so no translation has
to be trusted. Ivy and Lean would each need a second model of the protocol.

**D2 Two layers, `Voting` first.** `Voting` holds the argument that makes Paxos safe, and its
proof stands alone. The cluster's proof then shows only that each priest's step is a `Voting` step
or leaves `Voting`'s variables unchanged. A single proof over the cluster would mix messages and
crashes into the quorum argument. The vendored `Voting.tla` is the same file in the Synod and
Multi-Paxos examples, so one proof serves both.

**D3 Proofs in their own modules.** `proof/VotingProof.tla` extends `Voting`, and
`proof/SynodProof.tla` extends `SynodCluster`. The vendored modules stay unchanged copies, `tla-rs`
does not load the proofs, and generated files keep their hashes. Writing the proofs into
`Voting.tla` would end its status as an unchanged copy.

**D4 The constants stay symbolic, under stated assumptions.** `SynodProof` assumes:
- `N \in Nat \ {0}`;
- `MaxBallot \in Nat` and `MaxDecree \in Nat`;
- `Buggy = FALSE`.

That majorities intersect is proved, from `FS_MajoritiesIntersect`, and is not assumed. `Voting`'s
own assumption about quorums is then a proved fact for the cluster. The models replace `Voting`'s
`Ballot` with a finite set; the proofs use its definition, `Nat`.

**D5 Find the invariant with `tla-rs`, then prove it.** Each candidate clause is first checked on
the reachable states of the Synod model, which refutes a false clause with a trace. That does not
show a clause is inductive: `Node` has too many values to start from every state that satisfies the
candidate, as was done for `Voting`. A clause that holds but is not inductive shows up as a failed
proof step. The first candidates:
- at most one decree is sent in `BeginBallot` for each ballot;
- `LastVote(b, p, vbal, vdec)` reports `p`'s latest vote below `b`, and `p`'s `nextBal` is at
  least `b`;
- a polling priest's decree is safe at his ballot;
- `Voted(b, p)` implies that `p` voted in `b`;
- a `Success` carries a chosen decree.

**D6 A gate that refuses what looks proved and is not.** It runs `tlapm --strict`, which exits
with an error on missing or omitted steps and failed obligations. Two gaps remain:
- **Citing an unproved theorem.** `Voting` states theorems without proof, under names a proof can
  cite. The gate refuses a citation of a theorem unless a checked proof module or TLAPS's library
  states it.
- **An extra assumption.** The gate compares each `ASSUME` and `AXIOM` with a committed list. `tla-rs`
  evaluates the listed assumptions in the Synod model, which shows that they can hold together.

Fixtures with an omitted step, a false theorem, a cited unproved theorem and an undeclared
assumption must each be refused.

**D7 Decide on the other protocols from the Synod's measured cost.** Multi-Paxos refines one
`Voting` per decree number and would reuse `VotingProof`. Viewstamped Replication and Raft refine
nothing here, so each would need an invariant and a proof of its own.

**D8 Pin `tlapm` by commit.** The last versioned release, 1.5.0, dates from October 2022 and ships
only an Intel build for macOS. The 1.6.0 pre-release has an arm64 macOS build, but its files are
rebuilt from the latest commit, so its download link pins nothing. The pinned commit must be one
whose build is native on Apple Silicon. The gate records the commit and
refuses another version. CI builds that commit from source with `scripts/install-tlapm.sh` and caches
the result. The proofs are checked with the 1.6.0 pre-release
for arm64 macOS that reports commit `bfa23dc`; its archive `tlapm-1.6.0-pre-arm64-darwin.tar.gz` has
the SHA-256 `2fb5718514bb7da8288d76043ddcbe88c3d745e6f8d6935e984f7406acccdd31`, and every program in
it is arm64.

## What is established, and how

| Claim | How |
|---|---|
| `Voting` is safe, for any acceptors with intersecting quorums | Proved |
| The Synod cluster refines `Voting`; written outcomes agree; for any `N`, `MaxBallot`, `MaxDecree` | Proved, under D4's assumptions |
| `Voting`'s `Inv` is inductive at 3 and 4 acceptors, 2 ballots, 2 values | Checked within bounds, 2026-12-16 |
| The generated `step` equals the specification's `Step` | Checked within bounds, by `add-tla-generation`; unchanged here |
| The specification describes Paxos as intended | Reviewed; `paper/README.md` lists the departures |
| `tlapm`, its provers and its library | Trusted |
| `tlapm` and `tla-rs` read the modules alike | Trusted |

## Risks / Trade-offs

- **TLAPS may be unable to cite `Voting`'s proved theorems through an `INSTANCE`.**
  `tlaplus/Examples` reports an allocator proof blocked on facts from instantiated modules. → Task
  1.3 tests this before any long proof. The fallback proves the needed lemmas in `SynodProof`, over
  the instance's definitions.
- **The cluster's invariant may be hard to find.** → `tla-rs` refutes false clauses early, and the
  published Paxos proof gives the shape. `Voting`'s proof is useful even if this part stops.
- **The provers may not handle `Step`,** a 14-way `CASE` over records. → One lemma for each event,
  each unfolding only the operators it uses.
- **A `tlapm` update may break proofs.** A published Multi-Paxos proof lost 5 obligations that way
  (arXiv 1802.09687). → The pinned commit changes only with a passing gate.
- **An Intel prover on Apple Silicon.** Apple is phasing Rosetta out, so nothing here may need it.
  TLAPS's build notes still ask for it, but its build downloads an arm64 Z3 (5.4.1) on Apple
  Silicon. → Task 1.1 confirms that every bundled executable is arm64. If one is not, the fallback
  is a native build of that prover, not Rosetta.
- **A proof can be read as covering the Rust.** → The README states the limit beside the claim,
  and the receipts keep their line that their run checks no proof.

## Results

- **Size:** 1,579 lines of proof modules, 1,524 obligations. The gate takes 4 to 6 minutes on 16 cores.
- **Bugs found:** none. The specification was proved as it was, and no generated crate changed.
- **What was hard:** the invariant. It must hold in every state and be strong enough to prove itself across each
  step, while `tla-rs` can refute a clause but not show that it is inductive. The quorum argument was the smaller
  part; most obligations are about messages that stay true while other priests move.
- **Next (D7):** the other examples, see `../../../notes/archive/2026-12-16-next-examples.md`.

## Critical-thinking review

| Element | Where it is met |
|---|---|
| Purpose | *Why* in the proposal: safety beyond the checked bounds |
| Question | Does the Synod's specification keep its outcomes equal for every cluster size? |
| Information | The table of published proofs; the inductiveness runs |
| Inferences | The table of what is proved, checked, reviewed and trusted |
| Assumptions | D4, compared with a committed list by the gate |
| Concepts | Inductive invariant, refinement, intersecting quorums |
| Implications | A specification change may cost a proof repair; a second TLA+ tool to keep pinned |
| Points of view | Protocol engineers, who read TLA+; auditors, who need the assumptions and limits |

| Standard | Where it is met |
|---|---|
| Clarity, precision | Each claim names the constants it ranges over |
| Accuracy | The state of each published proof was read from its source |
| Relevance | The non-goals name what the proofs do not cover |
| Depth, breadth | The risks with their fallbacks; D1–D3 and D8 name alternatives |
| Logic | `Voting` is proved first, and the cluster's claims follow from it through the refinement |
| Fairness | The proof's limits stand beside its claims |

## Open Questions

- How CI gets the pinned `tlapm` (D8): it builds it from source and caches the build.
- Whether theorems can be cited through an `INSTANCE`: yes (task 1.3). `SynodProof` instantiates
  `VotingProof`, and the citation fails unless the instance's assumption is proved and cited.
- Whether a receipt should later refer to the proofs. That would change the generator and the
  Synod's committed files, so it is left out here.
