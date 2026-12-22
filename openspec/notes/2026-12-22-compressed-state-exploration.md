# Compressed states: explicit enumeration, Z3, and what fits UltraState

A research note of 2026-12-22. It starts from Barnat and Bauch's [*Control Explicit—Data Symbolic Model
Checking*](https://arxiv.org/abs/1303.7379) [1] and from an idea of bhaskark_la in the
Stateright Discord, a hybrid of Stateright and Z3 [19]. It asks three questions: how explicit enumeration relates to what
Z3 solves, what the state of the art is, and which compressed state still proves that no sequence of transitions violates
our claims.

The literature was read as marked under [Sources](#sources). The measurements come from a throwaway program outside the
repository. Nothing in the repository was changed but this note.

## In short

- **The link between the two worlds is the transition function.** Enumeration computes `step` on one state. A solver
  gets `step` as a formula and handles a set of states at once.
- **The hybrid has been built.** Paper [1] led to SymDIVINE [2]. Its cost moved from the number of states to one
  question, asked again and again: *are these two symbolic states equal?* That question took most of the time [3].
- **Our models allow a cheaper compression that needs no solver.** `net` only grows and no claim reads it. Of two states
  that differ only in `net`, the one with more messages can do all that the other can. It is enough to keep the largest.
- **Measured, the compression is large where the network dominates.** VSR falls from 18,182,118 states to 55,724, Raft
  over two terms from 48,278,483 to 67,826. It is small for Multi-Paxos (1.8×) and absent for Raft's reads (1.0×).
- **It reached a bound that full exploration did not.** Raft with two terms *and* logs of two entries ends in 9 s and
  0.8 GB. The full exploration [had passed 45 GB](../../examples/raft/raft_core/spec/README.md#the-bounds) without ending.
- **Two limits.** It serves safety claims only. And Raft's history `committed` reads `net`, which leaves
  `AppliedCommitted` without a proof under this compression.
- **Z3 has a place, but a different one:** questions about one step over large data, not the search itself.

## How enumeration becomes a formula

A model is a set of initial states `Init`, a step `s' = step(s, e)`, and a claim `P`.

| | Explicit | Symbolic |
|---|---|---|
| A state | one value | a formula `φ(x)`, true of a set of values |
| A step | call `step(s, e)` | `φ'(x') = ∃ x, e : φ(x) ∧ guard(x, e) ∧ x' = step(x, e)` |
| Is the claim violated? | evaluate `P(s)` | is `φ(x) ∧ ¬P(x)` satisfiable? |
| Seen before? | look up a hash | is `φ'(x) ∧ ¬φ(x)` unsatisfiable? |

Two ways to use the formulas differ in what they prove:

1. **Unrolling (bounded model checking).** Ask for `Init(x₀) ∧ step(x₀, x₁) ∧ … ∧ step(xₖ₋₁, xₖ) ∧ ¬P(xₖ)`. A solution is
   a counterexample that can be replayed on the Rust. No solution proves the claim **for `k` steps only**, unless `k` is
   known to reach every state.
2. **Induction.** Ask whether one step can leave an invariant: `Inv(x) ∧ step(x, x') ∧ ¬Inv(x')`. No solution proves the
   claim for any number of steps, but someone must find `Inv`.

The description in [19], "whether there exists any sequence of vote deliveries that violates our safety property", holds
without a bound only if one of these gaps is closed: a bound on the length, or an induction. A tally has a natural
bound, since each validator's vote counts once. A whole protocol has none that is so short.

### The hybrid

Split a state into a control part `c` and a data part `d`. Keep `c` as a value and all `d` seen with it as a set:
`(c, {d₁, d₂, …})`, a *multi-state* [1]. The search is still a graph search over the `c`, and each edge transforms a set.
A step needs two operations, `prune` (keep the data that satisfies a guard) and `apply` (assign), and the search needs a
decidable comparison of sets [1, §3.2].

Three points of paper [1] bear on us:

- **Its case study uses no solver.** It stores the sets explicitly, on Peterson's protocol with one added variable. It
  names bit-vector formulas as the promising next step.
- **Merging by inclusion is wrong for LTL.** Replacing a set by a larger one can create a loop that no run has [1, §3.2].
- **It can make matters worse.** A loop that counts down gives as many multi-states as states, and they overlap
  [1, Example 3].

## The state of the art

### Control explicit, data symbolic

| Work | What it adds | What it teaches us |
|---|---|---|
| SymDIVINE, 2016 [2] | multi-states as bit-vector formulas, for C and C++ through LLVM | the direct successor of [1] |
| Slicing and caching, 2017 [3] | splits a state into independent parts and caches queries | most time goes to quantified equality queries; the improvement saves about 40 % |
| Symbolic computation by program transformation, 2018 [4] | moves the symbolic data into the program; compares states without quantifiers | SymDIVINE was "significantly slower" in its comparison: the cheaper comparison won |

We found no successor of this line after 2018. That is a limit of our search, not a proof that there is none.

### Keeping only the largest set

- **Timed automata** do this as standard practice: an explicit location with a symbolic zone of clock values, of which
  only the maximal zones are stored. This is sound for reachability and unsound for liveness [5, 6].
- **Symbolic execution** in Java PathFinder checks whether a symbolic state is subsumed by an earlier one [7].
- **Security protocols:** Maude-NPA discards states that others subsume, with a proof of completeness [8].
- **Well-structured transition systems** give the theory: where a larger state can do all that a smaller one can, sets of
  states can be represented by their extreme elements [9].

### Distributed protocols

| Work | Idea | Result it reports |
|---|---|---|
| Local model checking, 2011 [10] | one shared network that only grows, and each node's states stored apart; combinations are checked for validity only when a claim fails | Paxos with one proposal: 1514 s → 5.16 s, or 189 ms when tuned to the invariant |
| MP-Basset, 2011 [11] | receive a quorum of messages in one transition, with partial-order reduction | up to 92 % less memory, 85 % less time |
| Threshold automata: ByMC [12], TACO, 2026 [13] | replace sets of votes by counters, prove for any number of nodes | seven algorithms that were out of reach before [12]; needs a model written for the method |
| Apalache, 2019 [14] and 2023 [15] | TLA+ to SMT | on three protocols 28–29 instances solved in time, TLC 8 [15]. Unrolling slows sharply past 10–15 steps, above all for Paxos and Raft [14] |
| TetraBFT, 2024 [16] | Apalache on an inductive invariant | unrolling judged unrealistic; the inductive check took about three hours |
| Veil, 2026 [17] | explicit checking, SMT and Lean together; replaces the network by a history that only grows | the combination of engines is current practice, each for its own question |

Our models have up to 41 steps of depth (`MCVsrCluster`), well past the range in which [14] reports quick unrolling.

**The closest relative of what we need is local model checking** [10]. It uses the same fact, that the network may only
grow, and goes further: it separates the nodes too. It pays with combinations that no run reaches, which it must then
rule out one by one.

### The hybrid of Stateright and Z3

bhaskark_la described it in the Stateright Discord [19]: Stateright explores the control states, Z3 takes the parts heavy
in data, and the transition relation is extracted from Rust methods. The message reports this for TiKV's Raft and
smoltcp's TCP Reno, about 8× faster than explicit exploration. We found no publication or repository to check these
results against, so they stand here as reported. The idea is sound and has the precedents above. The hard part is the one it names in
passing, "preserving the relationships between them". If the symbolic part forgets how the data relates to the control
state, it reports violations that no run reaches. The [union experiment](#a-tempting-shortcut-that-fails) below shows
this on VSR.

## What fits UltraState

### The observation

Every generated cluster has the same form:

- `net` holds every message ever sent, and a delivery leaves it there. It **only grows**.
- `step(node, event)` does not see `net`. The search reads it only to list the messages that can be delivered.
- No claim that the crates evaluate reads `net`. `TypeOK` does, but if it holds for a set of messages, it holds for each
  subset.

Call everything but `net` the *control* of a state. Let `(c, M)` and `(c, M')` be states with `M ⊆ M'`. Then `(c, M')`
**covers** `(c, M)`:

> **Lemma.** If `(c, M)` takes a step to `(d, K)`, then `(c, M')` either takes the same step to some `(d, K')` with
> `K ⊆ K'`, or it stands still, has `d = c`, and already holds `K`.

*Why.* The event is a local one or a message of `M`, so it is available in `M'`. `step` sees the same node and event, so
it gives the same node and messages `out`. Then `K = M ∪ out ⊆ M' ∪ out = K'`. `Take` leaves out a step only if the node
stays and `out ⊆ M'`; then `K ⊆ M'` already. ∎

By induction, every reachable state is covered by one that is kept, and the claims, which read only `c`, hold of both or
of neither. So it is enough to keep, for each control, the states whose `net` is not contained in another's.

The lemma needs one more condition: **the history variables must be computed from the node and the event, not from
`net`**, and must not change in a step that stands still. `gen` does not check this today. For VSR and the Paxos models it
follows from reading `next`: their histories change only when the node does. In Raft's reads, `still` can change while
the node stays, so there only the comparison with the full exploration supports it.

### Where Raft breaks the condition

Raft's `committed` is computed by [`NewlyCommitted(new, msgs, out)`](../../examples/raft/raft_core/spec/RaftCluster.tla),
which looks for acknowledgements **in `net`**. With more messages, `committed` can be larger. So `committed` must be
part of the order, not of the control: a state covers another if both its `net` and its `committed` contain the other's.
What that preserves depends on the claim:

| Claim | A larger `committed` makes it | Preserved |
|---|---|---|
| `ElectionSafety`, `LogMatching`, `StateMachineSafety` | no different | yes |
| `LeaderCompleteness` (`∀ c ∈ committed`) | harder to satisfy | yes |
| `AppliedCommitted` (`∃ c ∈ committed`) | **easier to satisfy** | **not by this argument** |

A state that violates `AppliedCommitted` could be dropped in favour of a larger one that satisfies it. Two planted bugs
did not show this happening: the reduced search found the violation in both. That is no proof. Two repairs are possible:
compute `committed` from the nodes' own steps, or state the claim over data that does not depend on `net`.

For Raft the lemma itself is also open, since a step that stands still in the larger state could have added to
`committed` in the smaller. Here the evidence is the comparison with the full exploration, not an argument.

## Measured

Both searches ran on one thread of the same program, on a 16-core Apple Silicon machine, over copies of the generated
crates. The program stores whole states, not fingerprints. "Kept" counts the states left at the end. "Control" counts the
distinct controls: the full count divided by it bounds what **any** compression with an explicit control can reach.

| Model | Full | Control | Kept | Fewer | Time, full → reduced |
|---|---:|---:|---:|---:|---:|
| VSR, `MCVsrCluster` | 18,182,118 | 31,957 | 55,724 | 326× | 36.2 s → 0.7 s |
| VSR, `MCVsrClusterViews` | 115,291,260 ᵃ | 85,234 | 390,818 | 295× | not run → 11.7 s |
| Raft, `MCRaftCluster` | 403,101 | 8,709 | 8,709 | 46× | 2.0 s → 0.04 s |
| Raft, `MCRaftClusterTerms1` | 48,278,483 | 24,812 | 67,826 | 712× | 233 s → 0.4 s |
| Paxos, `MCSynodClusterLarger` | 5,152,404 | 109,296 | 111,738 | 46× | 19.1 s → 1.0 s |
| Paxos, `MCSynodCluster` | 3,085,868 | 67,626 | 68,500 | 45× | 10.3 s → 0.6 s |
| Multi-Paxos, `MCParliamentCluster` | 3,058,495 | 855,346 | 1,701,264 | 1.8× | 25.6 s → 15.4 s |
| Raft's reads, `MCRaftReadsCluster` | 79,507 | 79,507 | 79,507 | 1.0× | 0.1 s → 0.1 s |

ᵃ From the README of the specification; not explored again here.

Peak memory of the reduced search was 41 MB for `MCVsrCluster` and 175 MB for `MCVsrClusterViews`; the full explorations
recorded in the [README](../../examples/vsr/spec/README.md#the-generated-cluster) took 1.2 GB and 6.8 GB, with
fingerprints and ten threads.

**Why the gain differs.** Where the control determines `net`, nothing is left to compress. In Raft's reads the histories
do so completely. In Multi-Paxos they do so nearly: there are only 3.6 states for each control.

### Is the reduced search right?

- **Coverage.** For every model of the table but `MCVsrClusterViews`, a second pass took every state of the full exploration and looked for a kept
  state that covers it. None was uncovered, and no kept state was unreachable.
- **The counts agree** with those recorded in the repository for `MCVsrCluster`, `MCSynodClusterLarger`,
  `MCParliamentCluster`, `MCRaftCluster` and `MCRaftClusterTerms1`.
- **Planted bugs are found:**

| Model with a bug | Violated in the reduced search |
|---|---|
| VSR, `Buggy` | `CommitInLog`, `CommittedAgree`, `CommittedKept`, `CommittedSurvives`: the four of the full exploration |
| Paxos, `MCSynodClusterLargerBuggy` | `Consistent` |
| Multi-Paxos, `Buggy` | `Consistent` |
| Raft's reads, `Buggy` | `MajorityWasStillThere` |
| Raft, two terms, `Buggy` | `LeaderCompleteness`, `StateMachineSafety` |
| Raft, one term, a leader that commits without a majority | `AppliedCommitted`, as in the full exploration |

`Buggy` in Raft with *one* term violates nothing, in the full exploration as in the reduced one, so it is no control.

### Raft with two terms and logs of two entries

The README of Raft's specification says that no fully explored model covers an entry of an earlier term committed
through a later one (§5.4.2), or the repair of a log that differs before its last entry (§5.3). The reduced search
explores that model:

| `N = 3`, `MaxTerm = 2`, `MaxLog = 2`, `MaxValue = 0` | Kept | Time | Memory | Result |
|---|---:|---:|---:|---|
| as specified | 860,978 | 8.6 s | 0.8 GB | all five claims hold |
| commits an earlier term's entry by counting replicas (§5.4.2) | 1,081,835 | 16.1 s | 1.0 GB | `AppliedCommitted` violated |
| votes for a log that is less up-to-date (§5.4.1) | 1,247,864 | 16.1 s | 1.1 GB | `LeaderCompleteness`, `StateMachineSafety` violated |

This is a promising result, not a receipt. The crate was generated without its obligations, there is no full exploration
to compare with, and the open points about `committed` apply.

### A tempting shortcut that fails

Keeping **one** state for each control, with the union of all its networks, is smaller still and faster: 36,466 states in
0.14 s for `MCVsrCluster`. It is wrong for our purpose. It reported all four claims of the correct VSR as violated,
because the union mixes messages that no single run sends together. For the three Paxos models it raised no false alarm.
A pass by this method would be sound. A failure means nothing until its path is replayed.

This is the price of losing the relation between control and data, and the reason to keep several maximal networks for
each control: at most 59 for `MCVsrCluster`, 256 for `MCVsrClusterViews`, 226 for Multi-Paxos.

## What this cannot replace

- **Liveness.** Merging by inclusion can create loops that no run has [1, 5, 6]. `eventually` and fairness keep the full
  exploration.
- **The check `edges`.** It compares the successors of **every** reachable state with `tla-rs`; the reduced search skips
  most of them. `obligation_steps` already covers `step` on every node, but not the generated `next` of the cluster.
- **Equal state counts.** Receipts compare the number of states with `tla-rs`'s. A reduced run has no such number.
- **Shortest counterexamples.** Every path found is real, but this search takes the largest network first, so the path
  need not be the shortest.
- **The proofs.** TLAPS already proves the specifications safe at any size. The reduced search serves the stage before a
  proof exists, and the generated cluster at larger bounds.

## Where Z3 would help

The network is a bit set, and "contained in" is a few machine instructions, so a solver has nothing to add to the search
above. It suits questions with a large domain and few steps:

1. **`step` = `Step`, for all nodes.** `obligation_steps` enumerates the fields each arm reads and needs a special
   treatment when they take too many values, as `StartPolling` does with 154³. This is one step, without loops, for all
   inputs: the shape that solvers handle best. Kani [18] checks Rust this way. It needs `Step` as a formula or as a second
   Rust function, and whoever translates it joins what is trusted.
2. **Checking a candidate invariant** for one step, before a proof in TLAPS or Rocq. Apalache does this [14, 16].
3. **Data that is large and only compared or counted.** Only if a future specification has such data, such as weights or
   offsets, does a multi-state with a formula earn its cost. By [3], its comparison would then be the bottleneck.

**Counters in place of sets** (the vote tally of [19], threshold automata) compress further where only the number of votes
matters and the voters are interchangeable. In VSR they are not: the primary follows from the view number. And a counter
must not count one voter twice, which the set prevents.

## Recommendation

1. **Add the covering search to `ultrastate_sweep`** as a mode of its own. A model names its control and its order; the
   search keeps the maximal states. It refuses `eventually` properties, as symmetry refuses fairness today, and its receipt
   says "covered", never "states".
2. **Let `gen` decide whether the mode applies.** It already analyses which fields an arm reads. It would check that no
   claim and no history variable reads `net`, and otherwise not offer the mode. Plant a violation of each condition and
   list it under `conformance/refused/`.
3. **Decide what to do about Raft's `committed`.** Changing the specification makes its proof and receipts stale. The
   alternative is a proof that the present form is safe under the order.
4. **Let the result carry its own check.** The kept states are a certificate: the initial state is covered, each successor
   of a kept state is covered, and the claims hold of each. A second, simple program can check this without trusting the
   search.
5. **Compare with the full exploration on every model small enough,** in the tests of the mode.
6. **Then consider separating the nodes** as in [10], for Multi-Paxos, where the control itself is large.
7. **Leave Z3 out of the search.** Try it on `obligation_steps` first, as a separate experiment.

Steps 1, 2 and 5 are one change. Step 3 is a decision to take first, because it determines whether Raft benefits.

## Limits of this note

- The search is a trial on one thread, not reviewed code. It lies outside the repository and will not be kept unless
  someone asks for it.
- The lemma is argued here, not proved by machine.
- No solver was run. What is said about Z3's speed comes from the sources.
- We did not find the covering search described for a network that only grows in an explicit-state checker of protocols.
  Its parts are well known [5–10], so it should not be called new without a proper search.

## Sources

**Read** means that the relevant parts of the paper were read for this note; **abstract**, that only its summary was.

1. J. Barnat, P. Bauch. *Control Explicit—Data Symbolic Model Checking: An Introduction.* 2013.
   [arXiv:1303.7379](https://arxiv.org/abs/1303.7379). Read in full.
2. J. Mrázek, P. Bauch, H. Lauko, J. Barnat. *SymDIVINE: Tool for Control-Explicit Data-Symbolic State Space
   Exploration.* SPIN 2016. [doi:10.1007/978-3-319-32582-8_14](https://link.springer.com/chapter/10.1007/978-3-319-32582-8_14).
   Read in part.
3. J. Mrázek, M. Jonáš, J. Barnat. *SMT Queries Decomposition and Caching in Semi-Symbolic Model Checking.* 2017.
   [arXiv:1711.09084](https://arxiv.org/abs/1711.09084). Abstract and evaluation read.
4. H. Lauko, P. Ročkai, J. Barnat. *Symbolic Computation via Program Transformation.* 2018. [arXiv:1806.03959](https://arxiv.org/abs/1806.03959).
   Comparison with SymDIVINE read.
5. A. Laarman, M. C. Olesen, A. E. Dalsgaard, K. G. Larsen, J. van de Pol. *Multi-core Emptiness Checking of Timed Büchi
   Automata Using Inclusion Abstraction.* CAV 2013.
   [doi:10.1007/978-3-642-39799-8_69](https://link.springer.com/chapter/10.1007/978-3-642-39799-8_69). Abstract.
6. F. Herbreteau, B. Srivathsan, T.-T. Tran, I. Walukiewicz. *Why Liveness for Timed Automata Is Hard, and What We Can Do
   About It.* ACM TOCL, 2021. [PDF](https://www.labri.fr/perso/igw/Papers/igw-why20.pdf). Introduction read.
7. S. Anand, C. S. Păsăreanu, W. Visser. *Symbolic Execution with Abstract Subsumption Checking.* SPIN 2006.
   [PDF](https://cs.stanford.edu/people/saswat/research/spin06.pdf). Abstract.
8. S. Escobar, C. Meadows, J. Meseguer. *State Space Reduction in the Maude-NRL Protocol Analyzer.* 2011.
   [arXiv:1105.5282](https://arxiv.org/abs/1105.5282). Abstract.
9. S. Schmitz, P. Schnoebelen. *The Power of Well-Structured Systems.* 2014.
   [arXiv:1402.2908](https://arxiv.org/abs/1402.2908). Abstract and search summary.
10. R. Guerraoui, M. Yabandeh. *Model Checking a Networked System Without the Network.* NSDI 2011.
    [PDF](https://static.usenix.org/events/nsdi11/tech/full_papers/Guerraoui.pdf). Algorithm and evaluation read.
11. P. Bokor, J. Kinder, M. Serafini, N. Suri. *Efficient Model Checking of Fault-Tolerant Distributed Protocols.* DSN 2011.
    [PDF](https://www.plai.ifi.lmu.de/publications/dsn11-mpbasset.pdf). Abstract.
12. I. Konnov, H. Veith, J. Widder. *SMT and POR Beat Counter Abstraction: Parameterized Model Checking of Threshold-Based
    Distributed Algorithms.* CAV 2015.
    [doi:10.1007/978-3-319-21690-4_6](https://link.springer.com/chapter/10.1007/978-3-319-21690-4_6). Abstract.
13. P. Eichler, T. Baumeister, M. Sakr, M. Kalateh Dowlati, M. Völp, S. Jacobs. *TACO: A Toolsuite for the Verification of
    Threshold Automata.* 2026. [arXiv:2605.06118](https://arxiv.org/abs/2605.06118). Introduction read.
14. I. Konnov, J. Kukovec, T.-H. Tran. *TLA+ Model Checking Made Symbolic.* OOPSLA 2019.
    [doi:10.1145/3360549](https://dl.acm.org/doi/10.1145/3360549),
    [PDF](https://ilyasergey.net/CS6213/_static/06-tla/symbolic-tla.pdf). Evaluation read.
15. R. Otoni, I. Konnov, J. Kukovec, P. Eugster, N. Sharygina. *Symbolic Model Checking for TLA+ Made Faster.* TACAS 2023.
    [doi:10.1007/978-3-031-30823-9_7](https://link.springer.com/chapter/10.1007/978-3-031-30823-9_7). Evaluation read.
16. Q. Yu, G. Losa, X. Wang. *TetraBFT: Reducing Latency of Unauthenticated, Responsive BFT Consensus.* 2024.
    [arXiv:2405.02615](https://arxiv.org/abs/2405.02615). Section on Apalache read.
17. Y. Feng, Q. Zhao, D. Kafle, G. Pîrlea, V. Nesterov, R. Ahuja, L. Arquint, I. Sergey. *Efficient Multi-modal Verification
    of Distributed Protocols.* 2026. [arXiv:2612.22330](https://arxiv.org/abs/2612.22330). Introduction and the section on
    the network read.
18. R. Delmas, Z. Hassan and others. *Kani: A Model Checker for Rust.* 2026.
    [arXiv:2607.01504](https://arxiv.org/abs/2607.01504). Abstract.
19. bhaskark_la. Message on a hybrid of Stateright and Z3, in the Stateright Discord. Main idea attributed to this user;
    date and link not recorded. An excerpt was read; its results are not independently confirmed.

**Consulted, not relied on:**

- *Systematization of Knowledge: Formal Verification of Consensus Protocols.* 2026.
  [arXiv:2608.21935](https://arxiv.org/abs/2608.21935). An overview of which tool was used on which protocol.
- W. Cao and others. *Synthesizing Inductive Invariants for Distributed Protocols via IC3 and Large Language Models.* 2026.
  [arXiv:2605.24619](https://arxiv.org/abs/2605.24619). Finds the invariants that induction needs.
- *Specification and Verification with the TLA+ Trifecta: TLC, Apalache, and TLAPS.* 2022.
  [arXiv:2211.07216](https://arxiv.org/abs/2211.07216).
- O. Padon and others. *Paxos Made EPR.* 2017. [arXiv:1710.07191](https://arxiv.org/abs/1710.07191). Represents the state of
  the protocol by the set of messages sent.

**In this repository:** [`PROOF_TRANSFER.md`](../../docs/PROOF_TRANSFER.md) (Lemma 2 and the two fillings are a data
compression of the same family, already in use), [the VSR models](../../examples/vsr/spec/README.md), [the Raft
models](../../examples/raft/raft_core/spec/README.md), [`ultrastate_sweep`](../../crates/ultrastate_sweep/README.md).
