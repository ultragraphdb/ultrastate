# Examples: the big three of consensus

Each example takes one consensus protocol from its publication to a Lean
proof to generated Rust. Each has the same three folders, one for each
stage:

| Folder   | Holds                                                                                                  | Written by    |
|----------|--------------------------------------------------------------------------------------------------------|---------------|
| `paper/` | The publication, the sections in scope, the safety claims to prove, and every departure from the paper | Hand          |
| `proof/` | A Lake package: the protocol in `Core`, its proved theorems, its obligations, and its bounds           | Hand, in Lean |
| `code/`  | A Rust crate: the generated core, the traceability table, the receipt, and the back-to-back tests      | The emitter   |

| Example          | Publication                                                                                                    |
|------------------|----------------------------------------------------------------------------------------------------------------|
| [`paxos`](paxos) | Leslie Lamport, *The Part-Time Parliament*, ACM TOCS 16(2), 1998                                               |
| [`raft`](raft)   | Diego Ongaro and John Ousterhout, *In Search of an Understandable Consensus Algorithm*, extended version, 2014 |
| [`vsr`](vsr)     | Barbara Liskov and James Cowling, *Viewstamped Replication Revisited*, MIT CSAIL, 2012                         |

## The method

Each example follows four steps, in this order:

1. **Read** (`paper/`). Each section in scope becomes a row of the
   traceability table, and each safety claim the paper states becomes a
   theorem to prove.
2. **Depart in the open** (`paper/`). Each place where the model differs
   from the paper is listed with its reason. A paper's terms, ballots and
   views are unbounded, but a domain is not. So a step that would take such
   a number past its bound is an outcome of its own, which changes nothing
   and is listed here. A departure not listed is a defect of the model.
3. **Prove** (`proof/`). The protocol is written in `Core` and run as a
   cluster over a network that loses, duplicates and reorders messages and
   crashes nodes. The paper's claims are proved over every reachable cluster,
   and every way a generated step could fail is discharged before anything
   is generated.
4. **Generate and check** (`code/`). `lake exe emit` writes the core as safe
   Rust, and two runs check it against the compiled Lean semantics:
    - **Step agreement:** one step from every state the model admits.
    - **Cluster exploration:** the cluster explored within the bounds
      declared in `proof/`, with every explored step replayed.

   The paper's own scenarios run as scripted tests. A deliberate bug of
   the paper's own kind must be caught. The default run fits a ten-minute
   budget on every pull request. Larger bounds, where an example needs them,
   run only in `scripts/test-lean.sh --full` on a schedule.

The Rust in `code/` is committed and builds without Lean. `proof/` needs
the Lean toolchain it pins. `scripts/test-lean.sh` runs the proofs, holds
`code/` to the emitter's output, and runs the back-to-back tests.

Paxos comes first, because its Synod protocol is the smallest of the three
and is the first cluster the library proves. Viewstamped Replication and
Raft follow, on the same network and cluster.

The plan is the change `openspec/changes/add-core-generation/`: design G15
and G16, tasks 8 and 9.
