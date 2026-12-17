Work starts after group 9 of `add-tla-generation`. Each group ends with a review of its own diff,
with the findings fixed before the next group starts. A proof that needs a change to a
specification or a generated crate stops the work for a decision.

## 1. TLAPS and what it can do here

- [x] 1.1 Install a chosen commit of `tlapm` locally and run the published `Voting_proof.tla` and `Paxos.tla`; record
  the commit and the times; confirm that every bundled executable is arm64 and runs without Rosetta; settle how CI
  gets the same version (D8)
- [x] 1.2 Confirm that `tlapm` reads `SynodPriest`, `SynodCluster` and the vendored modules unchanged
- [x] 1.3 Test whether a theorem proved about `Voting` can be cited through `SynodCluster`'s `V == INSTANCE Voting`;
  if it cannot, record the fallback in the design
- [x] 1.4 Prove one `Step` event end to end, `NextBallot`, to learn how the provers handle the `CASE` and the records
- [x] 1.5 Review of group 1; go on only if 1.2–1.4 leave a workable path

## 2. The proof gate

- [x] 2.1 A script that runs the pinned `tlapm --strict` over every proof module, anew, under the watchdog, and a
  `make` target for it
- [x] 2.2 The check for cited theorems that nothing proves
- [x] 2.3 The committed list of assumptions, its check, and their evaluation by `tla-rs` in the Synod model
- [x] 2.4 Fixtures the gate must refuse: an omitted step, a false theorem, a cited unproved theorem, an undeclared
  assumption, another `tlapm` version
- [ ] 2.5 The CI job: nightly, and when a specification or a proof changes. Written; open until the first push that holds it, see "Next"
- [x] 2.6 Review of group 2

## 3. Voting is safe

- [x] 3.1 Port `AllSafeAtZero`, `ChoosableThm` and `ShowsSafety` from `Voting_proof.tla` into `proof/VotingProof.tla`,
  with their source and license
- [x] 3.2 Prove that a safe value stays safe across every step (the missing `SafeAtMonotone`)
- [x] 3.3 Prove that `Inv` holds initially and across every step, and so in every state
- [x] 3.4 Prove that at most one value is chosen, and that `Voting` refines `Consensus`
- [x] 3.5 Review of group 3

## 4. The Synod cluster refines Voting

- [x] 4.1 Write the cluster's candidate invariant and check it with `tla-rs` on the Synod model's reachable states;
  check that the model with `Buggy = TRUE` violates it
- [x] 4.2 Prove the assumptions of `Voting` for majorities of `N` priests
- [x] 4.3 Prove the invariant initially, and for the local events
- [x] 4.4 Prove the invariant for the received messages. One lemma for each part of the invariant, which covers
  every event, not one for each event
- [x] 4.5 Prove `Spec => VotingSpec`
- [x] 4.6 Prove `OutcomeChosen` and `Consistent` in every state
- [x] 4.7 Review of group 4

## 5. Claims and the next protocols

- [x] 5.1 `proof/README.md`: the theorems, their constants, the assumptions, what is trusted, and the limit to the
  specification; a pointer from the example's README
- [x] 5.2 Record the proofs' size, checking time and what was hard, in the design. The user decided on D7: the other
  examples come next, Multi-Paxos on hold for now
- [x] 5.3 The final checks: the proof gate, `make check-generated`, and `make build` and `make test` without TLAPS

## Next

Multi-Paxos, Viewstamped Replication and Raft come next. `../../../notes/archive/2026-12-16-next-examples.md` says what carries over and what each needs.
