# Generating the Rust

In this chapter, you generate a Rust crate from your specification, see what the generator refuses, and read
the code it writes.

## Run the generator

The generator, `gen`, writes into an existing folder:

```sh
mkdir -p my-election/out
cargo run --release -p ultrastate_codegen --bin gen -- \
    --multiple_out_files --check_crate --folder_out_name=my_election \
    my-election my-election/ElectionCluster.cfg my-election/out
```

The last line names the specification's folder, the model and the output folder. Of the options,

- `--folder_out_name=my_election` names the crate;
- `--multiple_out_files` splits it into small files, such as one per event, instead of a single `lib.rs`;
- `--check_crate` adds a second crate, which compares the first with the specification.

```text
wrote my-election/out/my_election (Int = i8, Set = u8)
published my-election/out/my_election: 33 written, 0 unchanged, 0 removed
published my-election/out/my_election_check: 70 written, 0 unchanged, 0 removed
```

Both crates take their settings from UltraState's Cargo workspace. Add them to `members` in the repository's
`Cargo.toml`:

```toml
    "my-election/out/my_election",
    "my-election/out/my_election_check",
```

Then build the protocol:

```sh
cargo build -p my_election
```

## What the generator refuses

Before it writes anything, `gen` checks that `Step` stays within your sets: every event must take every node in
`Node` to a node in `Node`, and every message sent must be in `Message`. Unlike the check of the design, this
one covers even nodes that no election reaches.

To see a refusal, let a node vote for the wrong candidate. In `ElectionNode.tla`, change the arm `Ask`:

```tla
         THEN Send([s EXCEPT !.vote = e.from + 1],
```

`gen` writes nothing. It names the arm, the field, and a node and an event that break the rule:

```text
gen: an obligation fails: ElectionNode.tla:31:8: the arm Ask: the next node leaves Node: its field vote is 3
  s = [me |-> 0, vote |-> -1, backers |-> {}, leader |-> FALSE]
  e = [tag |-> "Ask", to |-> 0, from |-> 2]
```

Node 2 asks node 0, which votes for node 3, and node 3 does not exist. Undo the change.

## From sets to types

The sets of your specification become Rust types, each as small as the model allows:

| TLA+ | Rust |
|---|---|
| `me : Id`, `vote : Id \cup {NoVote}` | `Int`, here `i8`, which holds -1 to 2 |
| `backers : SUBSET Id` | `Set`, here `u8`, one bit per node |
| `leader : BOOLEAN` | `bool` |
| `Message`, `Event` | a `struct` around an `enum` with one variant per tag |
| `out`, at most one message | `Option<Message>` |

Here is the node, without its comments:

```rust,ignore
pub struct Node {
    pub(crate) me: Int,
    pub(crate) vote: Int,
    pub(crate) backers: Set,
    pub(crate) leader: bool,
}
```

It takes four bytes. Your program reads the fields through methods and builds values through constructors. These
refuse whatever lies outside the specification's sets, such as a campaign that asks node 3:

```rust,ignore
assert_eq!(Event::campaign(3), None);
```

## From arms to functions

`CASE` becomes a `match`, and each arm a function:

```rust,ignore
pub fn step(s: Node, e: Event) -> NodeOut {
    match e {
        Event(EventCase::Campaign { to: e_to }) => step_campaign(s, e_to),
        Event(EventCase::Ask { from: e_from, .. }) => step_ask(s, e_from),
        Event(EventCase::Grant { from: e_from, .. }) => step_grant(s, e_from),
        Event(EventCase::Win) => step_win(s),
        Event(EventCase::Crash) => step_crash(s),
    }
}
```

A comment above each function names the line of the specification it comes from. This one counts the votes:

```rust,ignore
pub(crate) fn step_win(s: Node) -> NodeOut {
    if is_majority(s.backers) {
        quiet({
            let mut r = s;
            r.leader = true;
            r
        })
    } else {
        quiet(s)
    }
}
```

`step` only computes: it takes a node and returns the next one, with the message to send. It touches no network,
disk or clock. The crate uses neither the heap nor `unsafe` code, and needs no standard library.

The model's values are built in. `N` is the constant 3. `Buggy` is `FALSE`, so the function for `Crash` keeps
the vote, without a trace of the bug.

## Try the step in Rust

You tried `Step` on a campaign in TLA+. Here is the same question in Rust:

```rust,ignore
use my_election::{init_node, step, Event, Message};

let event = Event::campaign(1).expect("node 1 exists");
let r = step(init_node(0), event);

assert_eq!(r.node().vote(), 0);
assert_eq!(r.out(), Message::ask(1, 0));
```

So is the answer: node 0 votes for itself and asks node 1.

## What else the crates contain

Your program needs only `init_node`, `step` and their types. For the checks, `my_election` also contains the
whole cluster: its first state `init`, its `actions`, its step `next`, and your claim as `one_leader`.

`my_election_check` runs the comparison. It translates nodes, events and messages between Rust and TLA+, so that
both sides answer the same questions.

## Change the specification, not the Rust

Every generated file starts with a header, which contains this line:

```text
// GENERATED CODE. DO NOT EDIT: changes are lost when the file is generated again.
```

The header also records the specification, the model, the command and a hash of the inputs.

To change the protocol, change the specification, check it and run `gen` again. If nothing changed, `gen` leaves
every file alone. Otherwise it rewrites them all, since each header records the new inputs. For nine nodes, set
`N = 9` in the model: `Set` grows to `u16` by itself.

Commit the generated crates with the specification, as the repository does with its examples. A review then
shows what a change of the specification does to the Rust.

## What comes next

The Rust resembles the specification, but resemblance proves nothing. The next chapter compares the two in
every state of the model.
