## Context

Adding the three to the core's specification would change the proof of every rule and the receipt of the crates, and
the core's models already reach the limit of what can be explored.

## Decisions

**D1. Separate specifications beside the core.** None of the three changes the log. Each reads what the core reports
after a step, or the entries it commits, and gives the program something to do. The program connects them.

**D2. The core reports through a local event.** In the cluster models this event may carry any term and index, so the
claims of `raft_transfer`, and two of the three of `raft_reads`, need no promise of the core.

**D3. What reads rely on is written down and proved.** `RaftReadsFresh` states four promises of the core; the core's proof shows
them in `RaftPromises`. The two texts are compared by eye.

**D4. A bug that stops progress, stated as safety.** A handover that outlives its term is refused by `EndsWithItsTerm`,
where the mistake happens. That a handover succeeds is not claimed.

**D5. A control model without the claims.** The bug control must pass against its own model, so its configuration lists
`TypeOK` only.

**D6. Snapshots are left out.** They change most rules about an index, and belong in the core's specification.

## Risks

- **The program can break the connection.** If it reports the core late, the claims do not hold for it. Each README lists
  the rules.
- **Bounds in use.** Once a leader has begun `MaxRead` reads in a term, it begins no more; a crate for production needs
  bounds to match.
