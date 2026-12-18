# Running the Protocol

The generated `step` decides what a node does, but it sends nothing and stores nothing. That is the work of the
program around it. In this chapter, you run such a program, crash its nodes, and see what happens when it breaks
a promise to the specification.

The program is
[`examples/book/election/node`](https://github.com/ultragraphdb/ultrastate/tree/main/examples/book/election/node).
It runs one node, sends messages over UDP, and stores the node's vote in a file. It works on Linux and macOS.

## What the program must do

Your specification makes assumptions, and the checks hold only for a program that fulfills them:

| The specification assumes | So the program |
|---|---|
| A node changes only through `Step` | replaces its node only by the one `step` returns |
| A crash keeps the vote | stores a new vote before it sends the message |
| A node receives only messages that were sent to it | ignores everything else |
| Each node exists once | refuses to start a node that is already running |

The specification does *not* assume a reliable network: messages may be lost, repeated or reordered. UDP does all
of that, so UDP is good enough.

## Elect a leader

Create a folder for the votes, and start node 0:

```sh
mkdir -p target/votes
cargo run -p election_node -- 0 target/votes
```

The node listens for two seconds, then campaigns:

```text
node 0: has not voted
node 0: voted for 0, has the votes of 0
```

It has one vote of three and asks again every half second. Start node 1 in a second terminal:

```sh
cargo run -p election_node -- 1 target/votes
```

Node 1 hears the request while it listens, and votes:

```text
node 1: has not voted
node 1: voted for 0
```

Node 0 now has a majority:

```text
node 0: voted for 0, has the votes of 0 1, LEADS
```

Leave node 2 out for now.

## Store first, then send

This function stands at the center of the program. It takes an event, and returns the message to send:

```rust,ignore
pub fn take(&mut self, event: Event) -> Result<Option<Message>, NodeError> {
    let next = step(self.node, event);
    if next.node().vote() != self.node.vote() {
        self.file.store(next.node().vote())?;
    }
    self.node = next.node();
    Ok(next.out())
}
```

`step` decides, then the program stores a changed vote, and only then does the caller get the message. If storing
fails, the function returns an error, and nobody learns of a vote that a crash could erase.

In the other order, the node could send its vote, crash before storing it, and vote again after the restart.

Storing must survive a crash too. `store` writes the vote to a draft, waits until the disk has it, and renames the
draft. So the file always holds a whole vote, the old or the new one.

## Crash a node

Stop node 1 with <kbd>Ctrl</kbd>+<kbd>C</kbd> and start it again with the same command:

```text
node 1: voted for 0
```

It still knows its vote. A restart reads the vote and leaves everything else empty, as your `Crash` event does:

```rust,ignore
let node = Node::try_new(me, file.load()?, 0, false).ok_or(NodeError::UnknownNode(me))?;
```

The `0` is the empty set of votes received, and `false` says that the node does not lead.

Now crash the leader in the same way. It loses its lead, campaigns again, and node 1 repeats its vote:

```text
node 0: voted for 0
node 0: voted for 0, has the votes of 0
node 0: voted for 0, has the votes of 0 1, LEADS
```

Try to start node 1 twice, and the second copy stops, because each node has its own port and a port admits only
one program:

```text
election_node: the port of node 1 is not free: Address already in use (os error 48)
```

The number of the error depends on your system.

## Lose a vote

Node 0 leads. Stop node 1, delete its vote, and start it again:

```sh
rm target/votes/node-1.vote
cargo run -p election_node -- 1 target/votes
```

Wait until it votes for itself, then start node 2 in a third terminal:

```sh
cargo run -p election_node -- 2 target/votes
```

Node 1 wins the vote of node 2:

```text
node 1: has not voted
node 1: voted for 1, has the votes of 1
node 1: voted for 1, has the votes of 1 2, LEADS
```

Node 0 still leads in the first terminal. These are the two leaders of
[*Checking the Design*](checking-the-design.md), and you followed the trace that the model checker printed there.

The Rust has no bug: `step` did what the specification says, every time. But the specification assumes that a crash
keeps the vote, and you broke that assumption. Checks cannot protect a program that breaks them. A replaced disk
does the same harm, and so does a container without permanent storage.

To start a new election, stop every node first, then delete `target/votes`.

## Use your own crate

The program uses the repository's crate `election`. To run yours, change one line in the program's `Cargo.toml`:

```toml
election = { package = "my_election", path = "../../../../my-election/out/my_election" }
```

Nothing else changes, since you wrote the same protocol.

## What comes next

You took a protocol from an idea to a running program: you specified it, checked the design, generated the Rust,
compared the two, and kept the specification's assumptions in the program.

The next part explains what these steps rest on: how the comparison decides that the Rust and the specification agree,
and why a proof about the specification also holds for the Rust.
