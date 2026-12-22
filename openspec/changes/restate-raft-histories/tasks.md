## 1. The specification

- [ ] 1.1 `RaftCluster.tla` with `leaderLog`, `Replicated`, `IsCommitted` and the restated claims (D1 to D3)
- [ ] 1.2 `tla-rs` on `MCRaftCluster` and `MCRaftClusterBuggy`: the first holds with 403,101 states, the second violates
  `LeaderCompleteness`
- [ ] 1.3 The exploration scripts take the claims a crate must evaluate and fail when one is missing; a test with the wording
  the generator does not translate (D2)

## 2. Old against new

- [ ] 2.1 The scratch specification with both histories (D4), explored in full in `MCRaftCluster`, `MCRaftClusterValues` and
  `MCRaftClusterTerms1`: `SameCommitted` and `SameInherited` hold in every state
- [ ] 2.2 The same with two terms and logs of two entries, under a bound of states: no difference found
- [ ] 2.3 Errors planted in the new operators must break the comparison: a majority one server short, `k` from `i + 1`, and
  `leaderLog` recorded only at the election
- [ ] 2.4 The result, with its bounds, in `spec/README.md`

## 3. The covering search

- [ ] 3.1 The trait, the search and its report in `ultrastate_sweep` (D5), each type in a file of its own
- [ ] 3.2 Tests against the full exploration on small models; each condition broken once, and the comparison fails
- [ ] 3.3 Tests: a kept state overtaken, a path to a violation, each bound, each refusal, a property not covered
- [ ] 3.4 `scripts/mutants.sh` on the search; the comparison of sets and the dropping of states leave no survivor

## 4. Raft explored

- [ ] 4.1 `examples/raft/raft_core/cover` with the control, the order and the preserved claims (D6, D7), built for the
  committed crate and for generated ones
- [ ] 4.2 Compared with the full exploration on `MCRaftCluster` in its tests, and on `MCRaftClusterTerms1` on demand
- [ ] 4.3 `MCRaftClusterTerms` completes with the four claims covered; `MCRaftClusterBuggy` violates `LeaderCompleteness`
- [ ] 4.4 A command in `scripts/examples.sh`, a make target, and a step in Raft's CI job, within its budget of ten minutes

## 5. What becomes stale

- [ ] 5.1 Remove `examples/raft/raft_core/proof` (D8); `make check-receipts` reports no proof for it and passes
- [ ] 5.2 Generate the committed crates again; the files of `step` change in their headers only
- [ ] 5.3 TLC on `MCRaftCluster`, `MCRaftClusterValues` and `MCRaftClusterBuggy`; the rows of `conformance/expected.tsv`
- [ ] 5.4 `make receipt-raft`, `make check-raft-values`, `make check-raft-terms`, once each, after everything above is final

## 6. Documentation

- [ ] 6.1 `spec/README.md`, `paper/README.md` and `paper/TRACEABILITY.md`: the histories, the claims, and which gaps the
  exploration with two entries closes
- [ ] 6.2 No text says that Raft is proved: the root README, `examples/raft/README.md`, `raft_core`, `raft_reads`,
  `raft_sessions`, `docs/PROOF_TRANSFER.md`
- [ ] 6.3 The book: the claim quoted in `raft.md`, the 45 GB it reports, and what `comparing-raft-paxos-and-vsr.md` says of
  the proof
- [ ] 6.4 The covering search in the README of `ultrastate_sweep`, with its conditions and what it does not show

## 7. Finish

- [ ] 7.1 `make format && make fix && make build`, the tests of the crates touched, `make check-receipts`; `make test` left
  to CI
