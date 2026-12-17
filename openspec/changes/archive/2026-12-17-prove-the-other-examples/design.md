## Context

The proof gate, the pinned `tlapm` and the list of assumptions exist since `add-tlaps-proofs`. Each example
needs an inductive invariant of its own.

## Decisions

**D1. No specification changes.** A proof that needs one stops the work for a decision. None did.

**D2. Multi-Paxos proves its claims directly,** without `VotingProof`. `tlapm` fails on a parameterized
`INSTANCE` of `VotingProof`, one for each decree number. So the invariant states for each number what
the Synod's states once. That each number refines `Voting` stays model-checked, not proved.

**D3. Raft and Viewstamped Replication use tables that the specification does not keep.** Raft's invariant
says that a table exists with the log of each term's leader; that of Viewstamped Replication, tables with
the log of each view's primary and its length when the view started. Every log and message agrees with
them. The alternative, history variables, would change the specifications.

**D4. The invariant takes the state as arguments.** So one step of the cluster is proved as a chain of
smaller ones, whose states between are no states of the cluster: a term rises, then a vote is granted, then
a message is sent.

**D5. Each invariant was checked with `tla-rs` on a small model before it was proved,** with the tables as
extra variables, and the deliberate bug had to violate it.

## Risks

- **Upkeep:** a change to a specification can break its proof, which must be repaired before the gate passes.
- **Time:** the gate checks every module from an empty cache. GitHub stops the job after 120 minutes.
