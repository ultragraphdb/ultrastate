# UltraState

UltraState generates the core of a protocol as Rust from a TLA+ specification, and checks that the
generated code and the specification behave the same: in every state they can reach within the
model's bounds, both have the same next states.

> There is an emerging idea that AI should use proof assistants like Rocq, Lean, or Isabelle/HOL to
> verify the software it writes. The proof checker removes the need to trust the AI.
>
> — Zoe Paraskevopoulou, [The CertiRocq Verified Compiler](https://zoep.github.io/blog/2026/12/04/certirocq-verified-compiler/)

UltraState applies that idea with a model checker in place of a proof assistant. Whoever writes the
specification, a person or an AI, a machine checks it. The Rust code is
generated, then compared with the specification. The effort moves to the design, where a change is
cheap.

**[Read the book](https://ultragraphdb.github.io/ultrastate/):** *From Specification to verified Rust
With UltraState*.

## How it works

1. **Specify.** Write the protocol in TLA+: one operator, `Step`, that takes a node and an event and
   gives the node's next state and the messages it sends, and a cluster of such nodes with a network.
2. **Check the specification.** [`tla-rs`](https://github.com/bbcvc/tla-rs), a TLA+ model checker in
   Rust, checks the protocol's claims in every reachable state.
3. **Generate.** `gen` first checks that every arm of `Step` is defined and stays within its types.
   Then it writes the node and the cluster as a Rust crate, and a second crate that checks the first.
4. **Compare.** The check crate explores every reachable state of the generated cluster and compares
   its next states with the specification's. It also checks that the Rust `step` gives what the
   specification's `Step` gives on every node and event at the crate's size, reachable or not.
5. **Break it on purpose.** A copy generated with a deliberate bug must fail the same checks.

The results go into a receipt beside the crate: each claim with the check behind it, the bounds, the
SHA-256 of the specification's files and of the generated core, and what is *not* claimed. A run with a
failing check writes no receipt.

A receipt names the SHA-256 of each file of the specification, comments included. After any change to a
file, even to a comment, generate the crates again and run the checks again: `make check-receipts` names
the receipts and the commands.

## What the code looks like

An arm of single-decree Paxos in [TLA+](examples/paxos/paxos_single/spec/SynodPriest.tla):

```tla
[] e.tag = "NextBallot" ->
     IF e.b >= s.nextBal THEN Quiet([s EXCEPT !.nextBal = e.b])
     ELSE Quiet(s)
```

The Rust [generated from it](examples/paxos/paxos_single/out/paxos_single/src/step/next_ballot.rs):

```rust
pub(crate) fn step_next_ballot(s: Node, e_b: Int) -> NodeOut {
    if e_b >= s.next_bal {
        quiet({
            let mut r = s;
            r.next_bal = e_b;
            r
        })
    } else {
        quiet(s)
    }
}
```

A program calls it through `step`, a pure function:

```rust
use paxos_single::{init_node, step, Event};

let priest = init_node(0);
let event = Event::next_ballot(0, 1).expect("ballot 1 lies within the model's bounds");
let after = step(priest, event);
assert_eq!(after.node().next_bal(), 1);
```

The generated core is `no_std`, allocates nothing and forbids `unsafe`. It does no I/O: the calling
program sends the messages `step` returns, and stores what must survive a crash, under
[rules that the safety of the whole depends on](docs/PROOF_TRANSFER.md#what-the-calling-program-must-do).

## What has been checked

Four consensus protocols, each taken from its paper, with three nodes:

| Example                                               | Bounds                                                        | Reachable states | Receipt |
|-------------------------------------------------------|---------------------------------------------------------------|-----------------:|---------|
| [Single-decree Paxos](examples/paxos/paxos_single)    | 2 ballots, 2 decrees                                          |        3,085,868 | [receipt](examples/paxos/paxos_single/out/paxos_single.receipt.md) |
| [Multi-Paxos](examples/paxos/paxos_multi)             | 2 ballots, 2 decrees, 2 decree numbers                        |        3,058,495 | [receipt](examples/paxos/paxos_multi/out/paxos_multi.receipt.md) |
| [Viewstamped Replication](examples/vsr)               | 2 views, a log of 1 entry, one crash of each of two replicas  |       18,182,118 | [receipt](examples/vsr/out/vsr.receipt.md) |
| [Raft](examples/raft/raft_core)                       | 1 election term, logs of 2 entries, 1 command                 |          403,101 | [receipt](examples/raft/raft_core/out/raft.receipt.md) |

In each of these states the generated code has exactly the specification's next states, and the
safety claims checked hold. Each example also has models with other bounds, such as Raft over two
terms, with 48 million states; not every check runs on those.

Three of these specifications also have a machine-checked proof that they are safe for any number of nodes,
with no bound on ballots, views or log lengths:

- [Single-decree Paxos](examples/paxos/paxos_single/proof) never decides two different values.
- [Multi-Paxos](examples/paxos/paxos_multi/proof) never decides two different values under one number.
- [Viewstamped Replication](examples/vsr/proof) never loses or changes a committed operation, for any odd
  number of nodes, once recovery is repaired as described below.

Raft has no such proof at present, and one in Rocq is planned. Its safety is shown for the models explored only.

Because `step` agrees with the specification on every node and event, each of these proofs holds for the generated
Rust too, at each size whose check passes, even one too large to explore.
[Why the proof carries over](docs/PROOF_TRANSFER.md) gives the argument and what it rests on.

[Beside Raft's core](examples/raft) stand three small specifications of what a program around it needs, each with its
own proof for any number of servers, crate and receipt:

- [Duplicate requests](examples/raft/raft_sessions): a command that a client sends again takes effect once.
- [Safe reads](examples/raft/raft_reads): a leader answers from its own state, and never from old data.
- [Handover](examples/raft/raft_transfer): a leader gives the leadership away, and a handover ends with its term.

Snapshots and membership changes are not specified, and a production implementation needs both.

The method also reproduces a known flaw in a paper. Recovery in *Viewstamped Replication Revisited*,
as published, can lose a committed operation, as
[Michael et al. reported in 2017](examples/vsr/paper/README.md#why-the-view-number-survives-a-crash).
The exploration finds it, and the example's specification repairs it.

## What you still have to trust

- **The specification.** The checks show that the code does what the specification says, not that the
  specification says what you want.
- **The bounds.** Nothing is shown about a crate beyond its own number of nodes, terms, log entries and
  crashes. The specifications, but for Raft's, are proved safe for every size, but a crate of another size needs its own
  check. That a protocol ever makes progress is not proved.
- **The proofs.** They rely on TLAPS, the TLA+ proof system, and its provers.
- **The tools.** `tla-rs` reads the specification and serves as the reference in the comparison, so an
  error in it could affect both sides. Its results are compared with those of TLC, the standard TLA+
  checker, [on 32 models](conformance); Viewstamped Replication is not among them. `rustc` is
  trusted too.
- **The comparison.** Two programs find which fields of a node each step reads, in the specification and
  in the Rust. They are tested, not proved.
- **The program around the core.** Networking, storage and timers are yours to write and test, within
  [the rules the proof assumes](docs/PROOF_TRANSFER.md#what-the-calling-program-must-do).

## Try it

You need Rust 1.90 or later. The first build fetches `tla-rs` from GitHub.

```sh
# Explore every state of the generated Paxos cluster: 3,085,868 states, about a second on 16 threads
cargo run --release -p paxos_single_check -- plain

# Compare the next states of the first 100,000 states with the specification's
cargo run --release -p paxos_single_check -- edges --max_states=100000
```

Generate the two Paxos crates yourself:

```sh
cargo build --release -p ultrastate_codegen
mkdir -p target/try
target/release/gen --multiple_out_files --check_crate --folder_out_name=paxos_single \
    examples/paxos/paxos_single/spec \
    examples/paxos/paxos_single/spec/config/MCSynodCluster.cfg \
    target/try
```

To specify a protocol of your own, start from [the examples' method](examples/README.md) and the
[subset of TLA+](openspec/specs/tla_core/spec.md) the generator accepts. To keep the specification and the crates in
a repository of your own, follow [this guide](docs/another_repository.md).

## Status

UltraState is at version 0.1 and under active development. The example crates show the method. They are not
production implementations: each accepts only values within its model's bounds, and leaves out parts
of its protocol, such as changing the group's members. Each example lists what it leaves out in
`paper/README.md`.

## What is where

| Path                                                     | Holds                                                                        |
|----------------------------------------------------------|------------------------------------------------------------------------------|
| [`crates/ultrastate_codegen`](crates/ultrastate_codegen) | The generator, `gen`                                                         |
| [`crates/ultrastate_tla`](crates/ultrastate_tla)         | Reads specifications through `tla-rs`, and checks them before generation     |
| [`crates/ultrastate_sweep`](crates/ultrastate_sweep)     | Explores every state of a model; its design follows [stateright](https://github.com/stateright/stateright) |
| [`crates/ultrastate_statechart`](crates/ultrastate_statechart) | Hierarchical state machines declared in Rust; independent of the generator |
| [`crates/ultrastate_sim`](crates/ultrastate_sim)         | A simulated disk, and the chooser of every random decision; for tests alone  |
| [`examples`](examples)                                   | The four protocols: paper, specification, generated crates; and the book's example |
| [`book`](book)                                           | [The book](https://ultragraphdb.github.io/ultrastate/); `mdbook serve book` shows it locally |
| [`conformance`](conformance)                             | The models on which `tla-rs` is compared with TLC; the errors the checks must refuse |
| [`openspec/specs`](openspec/specs)                       | The requirements on all of the above                                         |

[`RELATED_WORK.md`](RELATED_WORK.md) compares UltraState with other ways from a specification to code.
[`AGENTS.md`](AGENTS.md) holds the conventions for contributing, and `make` lists the targets.

## Acknowledgements

UltraState is built on [stateright](https://github.com/stateright/stateright), by Jonathan Nadal and the stateright
contributors. Its model checker gave `ultrastate_sweep` its design and its API: models and their properties, the
multi-threaded search, symmetry reduction, and the linearizability and sequential-consistency testers. Without
stateright, exploring every state of a generated protocol would have been impossible.

[tla-rs](https://github.com/bbcvc/tla-rs), by Chenglong (bbcvc), is the TLA+ model checker at the centre of every
check. It reads each specification, explores it, and serves as the reference against which the generated code is
compared, state by state; it runs without a JVM and gives the same answers as TLC. Without it, comparing a generated
crate with its specification inside a Rust test would not be possible.

UltraState rests on [TLA+](https://lamport.azurewebsites.net/tla/tla.html), the specification language by Leslie
Lamport, and on the work of the [TLA+ project](https://github.com/tlaplus): its model checker TLC, against which the
conformance gate compares tla-rs; fifteen models from [tlaplus/Examples](https://github.com/tlaplus/Examples) in
[`conformance/models`](conformance/models); and the modules of
[tlaplus/CommunityModules](https://github.com/tlaplus/CommunityModules). Their licences are in
[`conformance/licenses`](conformance/licenses).

Every proof is checked by [TLAPS](https://github.com/tlaplus/tlapm), the TLA+ proof system by INRIA and Microsoft
Research, now maintained under the Linux Foundation. Its proof manager and its library `TLAPS.tla` let UltraState prove
that a protocol is safe at any size, where a model checker covers only the sizes it explores.

`ultrastate_sim` follows [TigerBeetle](https://github.com/tigerbeetle/tigerbeetle)'s deterministic simulation testing:
every random decision is drawn from one seed, so that a failing run replays exactly, and a simulated disk injects the
faults of real drives. The disk came to UltraState through Longshore, UltraGraphDB and Apache Iggy, as `NOTICE` records.

`ultrastate_statechart` draws its machines in the Linear Statechart Notation by Miro Samek (Quantum Leaps), described in
the paper "State Machine Modeling for the AI Era: The Linear Statechart Notation" (2026,
[doi:10.5281/zenodo.24519410](https://doi.org/10.5281/zenodo.24519410); a copy is in
[`crates/ultrastate_statechart/paper`](crates/ultrastate_statechart/paper)) and shown in Quantum Leaps' interactive demo
[ai-statechart](https://github.com/QuantumLeaps/ai-statechart). The notation gives the crate's drawing its rows, rails
and lanes, so that a person and an AI can review the same machine as text.

`ultrastate_statechart`, `ultrastate_sim` and the explorer's techniques in `ultrastate_sweep` come from
[Longshore](https://github.com/carverauto/longshore) (Carver Automation Corporation); [`NOTICE`](NOTICE) records the chain
of the simulated disk.

The examples implement the protocols of these papers, each kept beside its example with a table that traces the
specification back to it:

- Leslie Lamport, "The Part-Time Parliament" (Paxos);
- Diego Ongaro and John Ousterhout, "In Search of an Understandable Consensus Algorithm" (Raft);
- Barbara Liskov and James Cowling, "Viewstamped Replication Revisited";
- Ellis Michael, Dan R. K. Ports, Naveen Kr. Sharma and Adriana Szekeres, "Recovering Shared Objects Without Stable
  Storage", whose recovery the VSR example follows.

## License

[Apache 2.0](LICENSE). `ultrastate_sweep`, whose design follows stateright, also carries stateright's
[MIT licence](crates/ultrastate_sweep/LICENSE-stateright).
