# Examples: the big three of consensus

Each example takes one consensus protocol from its publication to generated
Rust:

| Folder   | Holds                                                                                                  | Written by |
|----------|--------------------------------------------------------------------------------------------------------|------------|
| `paper/` | The publication, the sections in scope, the safety claims, and every departure from the paper           | Hand       |
| `code/`  | A Rust crate: the generated core, the traceability table, the receipt, and the back-to-back tests       | Generated  |

| Example                                                    | Publication                                                                                                    |
|------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------|
| [`paxos_part_time_parliament`](paxos_part_time_parliament) | Leslie Lamport, *The Part-Time Parliament*, ACM TOCS 16(2), 1998: the single-decree Synod protocol (§2, A1–A2)  |
| [`paxos_multi`](paxos_multi)                               | Leslie Lamport, *The Part-Time Parliament*, ACM TOCS 16(2), 1998: the multi-decree Parliament (§3)              |
| [`raft`](raft)                                             | Diego Ongaro and John Ousterhout, *In Search of an Understandable Consensus Algorithm*, extended version, 2014 |
| [`vsr`](vsr)                                               | Barbara Liskov and James Cowling, *Viewstamped Replication Revisited*, MIT CSAIL, 2012                         |

## The method

1. **Read** (`paper/`). Each section in scope becomes a row of the
   traceability table, and each safety claim the paper states becomes a
   property to check.
2. **Depart in the open** (`paper/`). Each place where the model differs
   from the paper is listed with its reason. A paper's terms, ballots and
   views are unbounded, but a domain is not. So a step that would take such
   a number past its bound is an outcome of its own, which changes nothing
   and is listed here. A departure not listed is a defect of the model.
3. **Specify and check.** The specification, the folder that holds it, and
   how its claims are checked are designed in the change
   `openspec/changes/add-tla-generation/`.
4. **Generate and check** (`code/`). The core is generated as safe Rust,
   explored with `ultrastate_sweep` within declared bounds, and every
   explored step is checked against the specification. A deliberate bug of
   the paper's own kind must be caught.

Single-decree Paxos comes first, because its Synod protocol is the smallest.
Multi-Paxos, Viewstamped Replication and Raft follow, on the same network and
cluster.
