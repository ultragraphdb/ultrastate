## Context

`RaftCluster.tla` keeps four histories: `elected`, `inherited` (each leader's log at its election), `committed` and
`applied`. `committed` grows by `NewlyCommitted(r.node, net, r.out)`, which looks for acknowledgements in `net`.

`RaftInvariant.tla` speaks of "a table L that the specification does not keep: L[t] is the log of the leader of term t, as
long as it ever was". The invariant is `\E L \in [Term -> Seq(Entry)] : Holds(L, …)`.

The covering search is described and measured in
[`2026-12-22-compressed-state-exploration.md`](../../../notes/2026-12-22-compressed-state-exploration.md). It rests on three
facts: `net` only grows, a server's step does not see it, and no history is computed from it. Raft breaks the third.

Before this design was written, the specification below was tried on a scratch copy; "Measured" gives the results.

## Goals / Non-Goals

**Goals:**
- An invariant of Raft that names a variable where it now claims that a table exists.
- The same claims with the same meaning, shown on every state the old specification reaches in three models.
- Raft over two terms with logs of two entries, explored to the end, for the claims the search covers.

**Non-Goals:**
- The proof in Rocq, or its invariant.
- A change to `RaftServer.tla`.
- Covering search as a generated mode, or for other examples.

## Decisions

### D1 `leaderLog` is a set of tuples

`leaderLog \subseteq Term \X Index \X Term \X Value` holds `<<the leader's term, index, the entry's term, its command>>`.

```tla
LogOf(s) == {<<s.currentTerm, i, s.log[i].term, s.log[i].val>> : i \in 1..Len(s.log)}

leaderLog' = IF r.node.state = "Leader" THEN leaderLog \cup LogOf(r.node) ELSE leaderLog
```

This is the type `inherited` has today, so the generator needs nothing new. A leader only appends to its log, so the set
holds one entry for each term and index. A function from terms to sequences would read more like the paper. The invariant
can define one from the set, and the set avoids a new kind of history in the generator.

### D2 `committed` becomes an operator

```tla
Replicated(logs, msgs, t, k) ==
  /\ \E v \in Value : <<t, k, t, v>> \in logs
  /\ \E l \in Server :
       IsMajority({l} \cup {q \in Server : \E j \in k..MaxLog : Ack(l, q, t, j) \in msgs})

IsCommitted(logs, msgs, t, i) == \E k \in i..MaxLog : Replicated(logs, msgs, t, k)
```

`LeaderCompleteness` and `AppliedCommitted` quantify over the entries of `leaderLog` for which `IsCommitted` holds.

An entry still counts as committed at the last acknowledgement of a majority, whether or not the leader learns of it.
Defining it by the leader's `commitIndex` was rejected: an entry whose leader crashes before it learns would no longer
count, and `LeaderCompleteness` would say nothing of it.

Storing the acknowledgements as a history was rejected too. It would let the covering search cover `AppliedCommitted`, but
it keeps 463,556 states instead of 68,654 with two terms, and with two entries it had passed 6.6 million, unfinished, when
stopped.

**The form matters to the generator.** It leaves an invariant it cannot translate "to the checks" and does not fail. The
fast exploration then does not evaluate it. That happened to both claims in two earlier wordings: with operators that read
the variables instead of taking them as parameters, and with `\E e \in logs : e[1] = t /\ …`. The wording above is
translated. So the exploration of Raft must name the five claims it expects (task 1.3).

### D3 `inherited` goes

An entry a leader appends carries the leader's own term. An entry of an earlier term was therefore in its log at its
election, so `inherited` is `{e \in leaderLog : e[3] < e[1]}`. `LeaderCompleteness` reads only such entries: it compares an
entry committed in term `t` with leaders of terms above `t`.

### D4 Old against new

A scratch specification keeps the old and the new histories and adds two invariants:

```tla
SameCommitted ==
  /\ \A c \in committed : <<c[2], c[1], c[3], c[4]>> \in leaderLog /\ IsCommitted(leaderLog, net, c[2], c[1])
  /\ \A e \in leaderLog : IsCommitted(leaderLog, net, e[1], e[2]) => <<e[2], e[1], e[3], e[4]>> \in committed
SameInherited ==
  /\ \A e \in inherited : <<e[1], e[2], e[3], e[4]>> \in leaderLog /\ e[3] < e[1]
  /\ \A e \in leaderLog : e[3] < e[1] => <<e[1], e[2], e[3], e[4]>> \in inherited
```

It is not committed: once the old histories are gone it has nothing to compare. The README records the result.

### D5 The covering search

The search is a type of its own in `ultrastate_sweep`, beside `CheckerBuilder`, whose runs promise to visit every state. A
model implements a trait with:

- the *control* of a state, compared by equality;
- `covers(a, b)`, for two states of equal control: whether `a`'s set contains `b`'s;
- for each property, whether it is *preserved*: if it holds in a state, it holds in each state that one covers.

The search keeps, for each control, the states that no other kept state covers. It drops a new state that a kept one
covers, and drops kept states that a new one covers, expanded or not. It ends when nothing is left to expand.

- **Controls are compared whole**, not by fingerprint, so no collision can drop a state.
- **Every kept state is reachable**, so a violation is real for every property. That a property holds is reported only if
  it is preserved; the others are reported as "not covered".
- **A path to a violation** comes from the predecessor and action recorded for each state, which outlive a dropped state. It
  need not be a shortest path.
- **`eventually` and `sometimes` properties, fairness and symmetry are refused.** Dropping states loses cycles and examples.
- **Bounds** on states and time end a run as they end the checker's, and the outcome fails.
- **The model may rank its states**, and the search expands the largest rank first. The rank decides only the speed. With
  two terms and logs of two entries, the number of messages as the rank makes the difference between 519 s, breadth first,
  and a few seconds: without it most states are expanded before a later one covers them.
- One thread.

### D6 Why it is sound for Raft

The control is `nodes`, `elected`, `leaderLog` and `applied`; the order is inclusion of `net`. Let `b` cover `a`, and let
`a` step to `a'` by server `p` and event `e`.

1. `e` is a local event or a message in `a`'s `net`, so `b` offers it too, and `Step` gives both the same result `r`.
2. If `b` takes the step, its histories change as `a`'s do, since none reads `net`, and its `net` still contains `a'`'s.
3. If `b` does not take it, then `r.node = nodes[p]` and `b`'s `net` holds all of `r.out`. The histories of `a'` are those of
   `a`: the server became leader of nothing new, applied nothing new, and the log of a leader is already in `leaderLog`. So
   `b` covers `a'`.

The last point of 3 holds in reachable states, because the step that made the server leader, or extended its log, recorded
the log.

| Claim | With more messages | Covered |
|---|---|---|
| `ElectionSafety`, `LogMatching`, `StateMachineSafety` | unchanged | yes |
| `LeaderCompleteness` | more entries are committed, so it is harder to satisfy | yes |
| `AppliedCommitted` | more entries are committed, so it is easier to satisfy | no |

`AppliedCommitted` is explored in full in `MCRaftCluster`, `MCRaftClusterValues` and `MCRaftClusterTerms1`. It is the claim
that sees the hazard of §5.4.2, and it sees it in the last of these.

### D7 The search for Raft is written by hand

`examples/raft/raft_core/cover` implements the trait for the generated `RaftCluster`, as `paxos_single/scripted` is written
by hand beside its generated crates. For a model whose crate is not committed, the script that builds that crate builds the
same source against it.

Having `gen` write it was put off. The generator could check that no history reads `net`, but not step 3 of D6, nor whether a
claim is preserved. Raft shows what such a check has to establish.

`MessageSet` has no test for inclusion. Adding one would change the generated core of every example and make every receipt
stale. The hand-written crate computes it from `iter` and `contains`, or keeps the set in words of its own if that is too slow.

### D8 The TLAPS proof is removed

It no longer matches the specification, and a proof beside a specification it does not speak of misleads. Removing only its
record would not do: a push that changes the gate proves every proof without a current record, and would fail. The proof
stays in the repository's history for whoever writes the Rocq invariant. `make check-receipts` then reports that `raft_core`
has no proof, and passes.

## Measured

On the scratch copy, on 2026-12-22, by the generated explorer, every state visited:

| Model | States today | States, new | Old and new histories agree |
|---|---:|---:|---|
| `MCRaftCluster` | 403,101 | 403,101 | in every state |
| `MCRaftClusterValues` (two commands) | 1,601,781 | 1,601,781 | in every state |
| `MCRaftClusterTerms1` (two terms) | 48,278,483 | 48,278,483 | in every state |

- All five state claims hold in the three models. The crates were generated with the obligations skipped.
- A copy of the server without the rule of §5.4.2 violates `AppliedCommitted`, and no other claim, in `MCRaftClusterTerms1`.
- The files of `step` differ from today's in nothing but their headers.

The covering search was measured with a throwaway program that added the lengths of the leaders' logs to the generated
state, not with this specification:

| Model | Kept | Time |
|---|---:|---:|
| `MCRaftCluster` | 8,709 | under 1 s |
| `MCRaftClusterTerms1` | 68,654 | 0.5 s |
| `MCRaftClusterTerms` (two terms, logs of two entries) | 897,050 | 11 s |

In the first, a comparison with the full exploration found every state covered and every kept state reachable.

Not yet run: `tla-rs` and TLC on the new specification, and the bug of §5.4.1 (`Buggy = TRUE`) against it.

## What is established, and how

| Statement | How |
|---|---|
| The new claims mean what the old ones meant | checked within the bounds of three models (D4) |
| `step` is `Step` | as today: the receipt's checks, on every pair the obligations admit |
| The covering search is sound for Raft | argued in D6; to be compared with the full exploration in two models (task 4.2), so far in one, by the throwaway program |
| The covered claims hold with two terms and logs of two entries | explored within bounds, resting on D6 |
| `AppliedCommitted` there | not established |
| Raft is safe at every size | **not established** until the proof in Rocq |
| The declarations in `cover` (control, order, preserved claims), `tla-rs`, rustc | trusted |

## Examined by the Miniature Guide

| Element or standard | Finding | Met in |
|---|---|---|
| Purpose | One proof of Raft, about a specification that names what the proof needs | proposal |
| Question | Can `committed` stop being stored without a claim losing its meaning? | D2, D4 |
| Information | Every state of three models, not a sample | Measured |
| Assumptions | A leader only appends; a leader's log is always recorded | D3, D6 |
| Concepts | "Covered" is kept apart from "explored" and from "proved" | D5, D6 |
| Implications | Raft is unproved for a time, and two further proofs rest on it | D8, Risks |
| Points of view | `commitIndex` as the definition, and acknowledgements as a history | D2 |
| Accuracy | The generator drops claims without failing | D2, task 1.3 |
| Precision | Which claims the search covers, by name | D6 |
| Logic | The step that stands still in the covering state | D6, point 3 |
| Fairness | What was not run is listed | Measured |

## Risks / Trade-offs

- [Raft has no proof for as long as the Rocq proof takes, and `raft_reads` and `raft_sessions` rest on it] → Their READMEs,
  the root README and `PROOF_TRANSFER.md` say so. Merging this change only together with the Rocq proof would avoid the gap
  and keep a branch open for longer.
- [Old and new could differ outside the three models, for example with an entry of an earlier term committed through a later
  one] → The scratch specification also runs under a bound over two terms with logs of two entries, which finds a difference
  but cannot exclude one.
- [A wrong declaration in `cover` hides a violation] → Tests compare it with the full exploration, and planted declarations
  that are wrong must make that comparison fail.
- [A claim is dropped by the generator again] → The exploration fails unless the five claims are evaluated.

## Migration Plan

One branch, in the order of the tasks, so that no commit on `main` has a stale receipt. Reverting the merge restores the
specification, the proof and the receipts together.

`add-rocq-proof-gate` does not touch `raft_core`, so neither change waits for the other. The Rocq proof of Raft needs both.
