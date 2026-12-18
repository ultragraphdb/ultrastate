# Comparing the Rust With the Specification

The generator is a program, and programs have bugs. So UltraState does not trust it, but compares every
generated crate with its specification. In this chapter, you run that comparison, then plant two errors in the
Rust and watch it catch them.

## Name the folders

The check crate reads your specification each time it runs. Create `my-election/config.path` to tell it where to
look:

```text
spec = .
config = .
lib = .
paper = .
out = out
```

Each line names a folder, relative to this file. Your specification and its model share one folder, so most lines
say `.`. Protocols from a paper keep their notes in `paper`; the election has none, but the line must be there.

## Compare every state

```sh
cargo run --release -p my_election_check -- edges
```

The build takes about half a minute, the check about a second. These lines give the result:

```text
states compared: 16415
edges generated distinct: 118623
edges tla-rs distinct: 118623
verdict: pass
```

The check visits every state, as the model checker did. In each, it computes the possible next states twice: the
Rust calls `step`, and `tla-rs` evaluates `Next` from your `.tla` files. Then it translates the Rust's answer to
TLA+ and compares the two. An *edge* is one step from a state to a next one.

Both sides start in the same state and agree on every next state. So the Rust reaches exactly the states of the
specification, and the claims you checked there hold here: no state has two leaders.

## Plant an error

For once, edit the generated Rust by hand. In `my-election/out/my_election/src/step/grant.rs`, let a new vote
replace the earlier ones instead of joining them:

```rust,ignore
pub(crate) fn step_grant(s: Node, e_from: Int) -> NodeOut {
    quiet({
        let mut r = s;
        r.backers = bit(i32::from(e_from));
        r
    })
}
```

First, check the claim on the Rust alone, without the specification:

```sh
cargo run --release -p my_election_check -- plain
```

```text
violated: none
verdict: pass
```

The claim holds, yet the Rust is wrong. This error only loses votes, and lost votes never make a second leader.
Now compare each step with the specification:

```sh
cargo run --release -p my_election_check -- steps
```

```text
failure: step and Step disagree
  node: Node { me: 0, vote: 0, backers: 1, leader: false }
    as [me |-> 0, vote |-> 0, backers |-> {0}, leader |-> FALSE]
  event: Grant { to: 0, from: 1 }
    as [tag |-> "Grant", to |-> 0, from |-> 1]
  generated: [node |-> [leader |-> FALSE, me |-> 0, vote |-> 0, backers |-> {1}], out |-> <<>>]
  tla-rs: [node |-> [leader |-> FALSE, me |-> 0, vote |-> 0, backers |-> {0, 1}], out |-> <<>>]
```

The report shows a node and an event, each in Rust and in TLA+, then both answers. Node 0 holds its own vote and
receives that of node 1. The specification keeps both; the Rust keeps only the new one.

Run `gen` again, with the command from the [last chapter](generating-the-rust.md). It restores the edited file:

```text
published my-election/out/my_election: 1 written, 32 unchanged, 0 removed
```

## Plant an error that no election reaches

In `step/win.rs`, let a node lead only if it also voted for itself:

```rust,ignore
    if is_majority(s.backers) && s.vote == s.me {
```

This looks harmless: a node receives votes only after it campaigns, and by then it has voted for itself. `plain`,
`steps` and `edges` all pass, because in every state that an election reaches, Rust and specification agree.

Still, `step` no longer equals your `Step`. One check finds the difference:

```sh
cargo run --release -p my_election_check -- obligation_steps
```

```text
failure: the arm Win of step reads me, and that of Step does not
failure: step and Step disagree
  arm: Win (exact)
  node: Node { me: 0, vote: -1, backers: 3, leader: false }
    as [leader |-> FALSE, me |-> 0, vote |-> -1, backers |-> {0, 1}]
  event: Win
    as [tag |-> "Win"]
  generated: [node |-> [leader |-> FALSE, me |-> 0, vote |-> -1, backers |-> {0, 1}], out |-> <<>>]
  tla-rs: [node |-> [leader |-> TRUE, me |-> 0, vote |-> -1, backers |-> {0, 1}], out |-> <<>>]
```

This node has two backers but has not voted. No election produces it, but `obligation_steps` does not run
elections: it takes its nodes from the set `Node`, reachable or not.

This matters in two cases:

- **Large protocols.** Where the states are too many to explore, `step` can still be compared.
- **Proofs.** A proof about the specification carries over to the Rust only if `step` equals `Step` on every node.

[How the Comparison Works](how-the-comparison-works.md) explains in detail why this check decides every node.

Run `gen` again to restore the file.

## How one check covers every node

Larger protocols have too many nodes to try each with every event. But each arm reads only some fields: `Win`
reads `backers` and nothing else. So the check tries every combination of the fields that an arm reads, repeats
them with other values in the remaining fields, and adds random nodes.

This suffices only if the Rust reads no further fields. The check searches the source code for them, and the first
line of the report above names one: in the Rust, `Win` reads `me`.

## The five checks

| Check | Compares | In your election |
|---|---|---|
| `plain` | nothing: it explores the Rust alone and checks `OneLeader` | 16,415 states |
| `alpha` | the translation between Rust and TLA+: no two values may become one | all 192 nodes, 23 events and more |
| `steps` | `step` with `Step`, on every node and event of an election | 417 pairs |
| `edges` | the first state, and the next states of every reachable state | 16,415 states, 118,623 edges |
| `obligation_steps` | `step` with `Step`, on nodes reachable or not | 200,960 pairs |

The comparison also notices a forgotten `gen`. If you change `N` in the model and do not generate again, `edges`
fails at once:

```text
failure: the initial states differ
```

## Keep a receipt

One command runs all the checks and records their results:

```sh
cargo run --release -p my_election_check -- receipt
```

If every check passes, it writes `my-election/out/my_election.receipt.md`. The receipt names the model, each claim
with the check behind it, and what the checks do *not* show. Commit it with the crates. With `--verify`, the
command repeats the checks and compares the results with the receipt.

## What comes next

Your Rust does what your specification says, for the model's three nodes. It still has no network and no disk.
The next chapter builds the program around it.
