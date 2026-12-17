# Electing a leader

[The book](../../../book) runs this example from specification to Rust. A campaigning node votes for itself
and asks another node for its vote. Each node votes for one node only. A majority of votes makes a node
leader.

- [`spec/ElectionNode.tla`](spec/ElectionNode.tla) specifies one node: `Step(s, e)` takes a node and an event to the
  next node and the messages it sends.
- [`spec/ElectionCluster.tla`](spec/ElectionCluster.tla) specifies `N` nodes and a network that loses, duplicates and
  reorders messages. It claims `OneLeader`: at any moment, at most one node leads.
- [`spec/config`](spec/config) holds two models of 3 nodes. In `MCElectionClusterBuggy`, a crash erases a node's vote.
- [`out`](out) holds the generated crates, `election` and `election_check`, and their receipt,
  [`election.receipt.md`](out/election.receipt.md).
- [`node`](node) holds `election_node`, a program written by hand that runs one node of `election`. It sends messages
  over UDP and stores the vote in a file.

An election can end without a leader: if every node votes for itself, none can win. The specification
claims nothing else.

## Checking the specification

Install `tla-rs` at the commit this repository pins:

```sh
cargo install --locked --git https://github.com/bbcvc/tla-rs \
  --rev f1f6c668965d044d0e055e080f4ce932b3903b46 tla-tools
```

Then, from `spec/config/`:

```sh
tla-rs MCElectionCluster.tla --config MCElectionCluster.cfg --library ..
tla-rs MCElectionClusterBuggy.tla --config MCElectionClusterBuggy.cfg --library ..
```

| Model                    | Result                                       | Distinct states | Time |
|--------------------------|----------------------------------------------|----------------:|-----:|
| `MCElectionCluster`      | no error                                     |          16,415 |  2 s |
| `MCElectionClusterBuggy` | `OneLeader` violated, in a trace of 10 states |          71,515 |  4 s |

The second run stops at the violation and prints the steps that led there. Node 1 votes for node 0, which
becomes leader. Node 1 crashes, forgets its vote, campaigns, and wins with node 2's vote.

## Checking the Rust

From the repository's root:

```sh
cargo run --release -p election_check -- edges   # compares the next states of every reachable state
make ci-election                                 # runs every check, and the bug
make receipt-election                            # runs the checks and a bug control; writes the receipt
```

A receipt names the SHA-256 of each file of the specification, comments included. After any change to a
file, even to a comment, generate the crates again and run the checks again: `make check-receipts` names
the receipts and the commands.

## Running the election

`election_node <node> <folder>` runs one node on this machine, under Linux or macOS. Two of the three nodes are
enough to elect a leader. Start each in a terminal of its own:

```sh
mkdir -p target/votes
cargo run -p election_node -- 0 target/votes
cargo run -p election_node -- 1 target/votes
```

The folder holds the votes. To start a new election, stop every node first, then delete the folder.
