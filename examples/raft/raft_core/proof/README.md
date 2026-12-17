# The proofs: Raft is safe at any size

The model checker explores Raft with 3 servers, 1 election term, logs of 2 entries and 1 command. These
TLAPS proofs cover the same specification for every number of servers and every largest term, log length
and command.

**They are about the specification.** They hold for a generated crate too once its check shows that the
Rust `step` agrees with `Step` on every node and event at the crate's size. Is the Rust proved for 5
servers? Yes, if you generate the crate for 5 servers and its check passes.
[`PROOF_TRANSFER.md`](../../../../docs/PROOF_TRANSFER.md#the-other-examples) gives the argument and the rules the
calling program must keep.

## What is proved

[`RaftProof.tla`](RaftProof.tla), for every `N` of at least 1, every natural `MaxTerm`, `MaxLog` and
`MaxValue`, and `Buggy = FALSE`, the five properties of the paper's Figure 3 and one more:

| Theorem | In every behaviour of `RaftCluster` |
|---|---|
| `OneLeaderPerTerm` | `ElectionSafety`: a term has at most one leader |
| `LeadersOnlyAppend` | `LeaderAppendOnly`: a leader never overwrites or deletes an entry of its log |
| `LogsMatch` | `LogMatching`: two logs with an entry of the same index and term agree up to that index |
| `LeadersComplete` | `LeaderCompleteness`: an entry committed in a term is in the log of every leader of a higher term |
| `StateMachinesAgree` | `StateMachineSafety`: no two servers apply different entries at one index |
| `AppliedIsCommitted` | `AppliedCommitted`: a server applies only committed entries |
| `TypesHold` | `TypeOK`: every state has the declared types |
| `RaftInvariant` | `RaftInv`, the invariant the others rest on, holds in every state |

[`RaftPromises.tla`](RaftPromises.tla) proves one more about the same servers, `RaftKeepsPromises`: what a server reports to
[`raft_reads`](../../raft_reads) after each step keeps the four promises on which a read without a log entry rests.

The network may lose, duplicate and reorder messages, and a server may crash and restart at any time.

**Not proved:** that a leader is ever elected or an entry ever committed, and that the specification
describes Raft as intended; [`../paper/README.md`](../paper/README.md) lists its departures from the paper.
The set of servers is fixed: membership changes are not part of the specification.

## What the proofs rest on

- **The assumptions** in [`assumptions.txt`](assumptions.txt), and no others. That two majorities share a server is proved, not assumed.
  `RaftAssumptions` lets `tla-rs` evaluate them, which shows that they can hold.
- **TLAPS:** `tlapm`, its provers (Z3, Zenon, Isabelle) and its library of theorems.
- **One reading of TLA+:** that `tlapm` and `tla-rs` understand the modules alike.

## How it goes

The invariant speaks of a table that the specification does not keep: for each term, the log its leader
had. It says that such a table exists, and that every log and every message agrees with it. Its operators
take the state as arguments, so one step of a server is proved as a chain of smaller ones: a term rises,
entries are written, an index is acknowledged, entries are committed.

## The modules

Each extends the one above it.

| Module | Holds |
|---|---|
| `RaftInvariant` | The invariant |
| `RaftLogs` | Two majorities share a server; logs that come from the leaders' logs; what stays true |
| `RaftServers` | Small steps: terms rise, messages are sent, votes are granted |
| `RaftElections` | Small step: a candidate with a majority becomes leader |
| `RaftLeaders` | Small step: a leader appends an entry |
| `RaftFollowers` | Small step: a follower writes a leader's entries |
| `RaftCommits` | Small steps: entries are acknowledged, committed and applied |
| `RaftSteps` | What one event does to a server |
| `RaftEvents`, `RaftCommands`, `RaftAppends` | Each event as a chain of small steps |
| `RaftProof` | The invariant in every state, and the theorems above |
| `RaftReports` | What a server reports of its term and its `commitIndex`, and what one step does to it |
| `RaftPromises` | That these reports keep the promises `raft_reads` relies on |

## Checking them

```sh
scripts/install-tlapm.sh                     # once: builds tlapm; needs opam with OCaml 5
TLA_RS=/path/to/tla-rs make check-proofs     # every proof without a current record
```

[`scripts/proof-gate.py`](../../../../scripts/proof-gate.py) checks every obligation from an empty cache, with
one pinned commit of `tlapm`. It refuses a citation of a theorem without a checked proof, and an
assumption that `assumptions.txt` does not list.

A proof that passes gets a record, `proof.receipt.md`. It names the SHA-256 of each module and configuration here,
of `assumptions.txt`, of each module of the specification the proof reaches and of
[the list of errors the gate refuses](../../../../conformance/README.md#the-errors-the-checks-refuse), and the
versions of `tlapm` and `tla-rs`. `make check-receipts` compares it with the files, on each push too. The nightly
run proves an example again only when its record is stale; `scripts/proof-gate.py --all` proves every one. All
else, `make check-receipts` included, needs no TLAPS.
