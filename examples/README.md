# Examples: the big three of consensus

Each example takes one consensus protocol from its publication to generated
Rust:

| Folder   | Holds | Written by |
|----------|-------|------------|
| `paper/` | The publication, the sections in scope, the safety claims, every departure from the paper, and the traceability table | Hand |
| `spec/`  | The specification; its models, each a module and its configuration, in `config/`; the modules it imports, in `lib/` | Hand |
| `proof/` | Optional: the TLAPS proofs that the specification is safe at any size, the assumptions they rest on, and the record of their check, `proof.receipt.md` | Hand; the record by the proof gate |
| `out/`   | The generated core and its check crate; their receipt, `<name>.receipt.md`; and a file for each further model explored, `<name>.exploration.md` | Generated; the receipts by the checks |

The file `config.path` beside these folders names each of them but `proof/`. The generator, the check crates and
the scripts read it when they run, so a folder that moves needs its line in that file changed, but
no build and no generation; `out/` is also named in the workspace's `Cargo.toml`. A receipt names its
files by name and SHA-256, and none of `paper/`, so a move leaves it valid. The generator writes `config.path` for a specification that has none.

A receipt names the SHA-256 of each file of the specification, comments included. After any change to a
file, even to a comment, generate the crates again and run the checks again: `make check-receipts` names
the receipts and the commands.

| Example                                    | Publication                                                                                                    |
|--------------------------------------------|----------------------------------------------------------------------------------------------------------------|
| [`paxos/paxos_single`](paxos/paxos_single) | Leslie Lamport, *The Part-Time Parliament*, ACM TOCS 16(2), 1998: the single-decree Synod protocol (§2, A1–A2) |
| [`paxos/paxos_multi`](paxos/paxos_multi)   | Leslie Lamport, *The Part-Time Parliament*, ACM TOCS 16(2), 1998: the multi-decree Parliament (§3)             |
| [`raft/raft_core`](raft/raft_core)         | Diego Ongaro and John Ousterhout, *In Search of an Understandable Consensus Algorithm*, extended version, 2014: election and log (§5) |
| [`raft/raft_sessions`](raft/raft_sessions) | The same, §8, and Diego Ongaro, *Consensus: Bridging Theory and Practice*, 2014, §6.3: duplicate requests |
| [`raft/raft_reads`](raft/raft_reads)       | The same two, §8 and §6.4: reads without a log entry |
| [`raft/raft_transfer`](raft/raft_transfer) | The dissertation, §3.10: the handover of leadership |
| [`vsr`](vsr)                               | Barbara Liskov and James Cowling, *Viewstamped Replication Revisited*, MIT CSAIL, 2012                         |

[`book`](book) holds the small examples of [the book](../book), which come from no paper.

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
   `openspec/changes/archive/2026-12-16-add-tla-generation/`.
4. **Generate and check** (`out/`). The core is generated as safe Rust,
   explored with `ultrastate_sweep` within declared bounds, and every
   explored step is checked against the specification. A deliberate bug of
   the paper's own kind must be caught.

Single-decree Paxos comes first, because its Synod protocol is the smallest.
Multi-Paxos, Viewstamped Replication and Raft follow, on the same network and
cluster. [Three small specifications](raft) stand beside Raft's core, each with its own proof and crate. The core itself has no proof at present.
