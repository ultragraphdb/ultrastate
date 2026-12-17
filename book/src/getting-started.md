# Getting Started

This chapter takes a small protocol through UltraState's three steps: check the specification, generate
the Rust, compare the two. Each step takes one command. Then a deliberate bug makes the check fail.

## Install the tools

You need Git and [Rust](https://rustup.rs) 1.89 or later with `rustfmt`, which `rustup` includes by
default.

Clone the repository, and run every command in this chapter from its folder:

```sh
git clone https://github.com/ultragraphdb/ultrastate.git
cd ultrastate
```

Install `tla-rs`, the model checker, at the commit UltraState uses:

```sh
cargo install --locked --git https://github.com/bbcvc/tla-rs \
    --rev f1f6c668965d044d0e055e080f4ce932b3903b46 tla-tools
```

## Meet the protocol

Three nodes elect a leader:

- A candidate votes for itself and asks another node for its vote.
- Each node votes for one node only.
- A candidate with a majority of the votes leads.

The network may lose, repeat and reorder messages, and nodes may crash and restart at any time. Still, at
most one node may lead at any moment. The specification calls this claim `OneLeader`.

The protocol lives in
[`examples/book/election`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/book/election):

| Path | Holds |
|---|---|
| `spec/ElectionNode.tla` | what one node does on each event |
| `spec/ElectionCluster.tla` | the nodes, the network and the claim |
| `spec/config/` | the models: how many nodes, with or without the bug |
| `out/` | the generated crates |

## Step 1: Check the specification

```sh
tla-rs examples/book/election/spec/config/MCElectionCluster.tla \
    --library examples/book/election/spec
```

Two of its last lines give the result:

```text
Model checking completed. No error has been found.
175582 states generated, 16415 distinct states found, 0 states left on queue.
```

A *state* records every node and every message sent so far. `tla-rs` tried every order of events and
reached 16,415 distinct states. In none do two nodes lead.

## Step 2: Generate the Rust

```sh
cargo run --release -p ultrastate_codegen --bin gen -- \
    --multiple_out_files --check_crate --folder_out_name=election \
    examples/book/election/spec \
    examples/book/election/spec/config/MCElectionCluster.cfg \
    examples/book/election/out
```

```text
wrote examples/book/election/out/election (Int = i8, Set = u8)
published examples/book/election/out/election: 0 written, 33 unchanged, 0 removed
published examples/book/election/out/election_check: 0 written, 70 unchanged, 0 removed
```

`gen` writes two crates: `election`, the protocol, and `election_check`, which compares it with the
specification. The repository already contains both, and the same specification always yields the same
code, so `gen` changed nothing.

The specification answers a request for a vote like this:

```tla
[] e.tag = "Ask" ->
     IF s.vote = NoVote \/ s.vote = e.from
     THEN Send([s EXCEPT !.vote = e.from],
               [tag |-> "Grant", to |-> e.from, from |-> s.me])
     ELSE Quiet(s)
```

The generated Rust does the same:

```rust,ignore
pub(crate) fn step_ask(s: Node, e_from: Int) -> NodeOut {
    if (i32::from(s.vote) == NO_VOTE) || (s.vote == e_from) {
        send(
            {
                let mut r = s;
                r.vote = e_from;
                r
            },
            Message(MessageCase::Grant {
                to: e_from,
                from: s.me,
            }),
        )
    } else {
        quiet(s)
    }
}
```

A node that has not voted, or has already voted for the sender, votes for the sender and replies. Any
other node ignores the request.

## Step 3: Compare the two

```sh
cargo run --release -p election_check -- edges
```

Four lines of the report matter here:

```text
states compared: 16415
edges generated distinct: 118623
edges tla-rs distinct: 118623
verdict: pass
```

An *edge* leads from one state to a possible next state. In each of the 16,415 states, the check compares
the generated Rust's edges with the specification's, which `tla-rs` computes. Both sides have the same
118,623.

## Watch a check fail

A check earns trust by failing when it should. In the model `MCElectionClusterBuggy`, a crash erases a
node's vote:

```sh
tla-rs examples/book/election/spec/config/MCElectionClusterBuggy.tla \
    --library examples/book/election/spec
```

```text
Error: Invariant OneLeader is violated.
Error: The behavior up to this point is:
```

Below these lines, `tla-rs` prints the ten states that lead from the start to the failure:

1. Node 0 campaigns, node 1 votes for it, and node 0 leads.
2. Node 1 crashes and forgets its vote.
3. Node 1 campaigns, node 2 votes for it, and node 1 leads too.

A test would have to crash the right node at the right moment. The model checker tries every moment, and
found this failure in seconds.

The bug also shows what your own program must do: store a node's vote before sending its messages.
Otherwise, a restart can elect a second leader.

## What comes next

You checked a design, generated its code, compared the two and caught a bug. The next chapters examine each
step, starting with the specification.
