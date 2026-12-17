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
