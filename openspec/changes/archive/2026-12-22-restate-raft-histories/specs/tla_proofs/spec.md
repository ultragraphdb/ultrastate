## REMOVED Requirements

### Requirement: Raft proved safe for every size
**Reason**: The proof speaks of the histories `inherited` and `committed`, which `RaftCluster` no longer keeps.
**Migration**: Raft is proved next in Rocq, from the specification with `leaderLog`. Until then its claims are explored
within bounds, and the documentation says that they are not proved. The TLAPS proof remains in the repository's history.

### Requirement: Raft keeps the promises its reads rely on
**Reason**: `RaftPromises` extends the removed proof and rests on its invariant.
**Migration**: The proof in Rocq is to establish the same promises. Until then `raft_reads` states them as an assumption
that nothing proves.
