# Checking the Design

Your specification passed its check. To learn what that means, you now break the protocol on purpose: you read
a counterexample, show that the protocol can elect a leader at all, and make a mistake that the check
overlooks.

Each experiment changes the files in `my-election` and runs the same command:

```sh
tla-rs my-election/ElectionCluster.tla
```

Undo the change before you start the next one.

## What the check does

`tla-rs` is an explicit-state model checker. It starts in the states that `Init` allows, takes every step that
`Next` allows from each state, breadth first, until no new state appears, and checks every invariant in every state.
A test follows one order of events; this check follows them all.

Its report counts the work:

```text
175582 states generated, 16415 distinct states found, 0 states left on queue.
The depth of the complete state graph search is 16.
```

- **Generated** counts a state again each time a step leads to it.
- **Distinct** counts each state once.
- **Left on queue** counts the states found but not yet explored. At zero, the check is complete.
- **Depth** counts the states on the shortest way to the farthest one: here 16 states, so 15 steps.

## Read a counterexample

In `ElectionCluster.cfg`, set `Buggy = TRUE`, so that a crash erases the node's vote. The check fails, and
prints a *counterexample*: the states that lead to the failure.

```text
Error: Invariant OneLeader is violated.
```

Start with the last state, where the claim fails:

```text
State 10: <Take(1,[tag |-> "Win"]) line 14, col 7 to line 16, col 37 of module ElectionCluster>
/\ net = { [to |-> 0, tag |-> "Grant", from |-> 1],
  [to |-> 1, tag |-> "Ask", from |-> 0],
  [to |-> 1, tag |-> "Grant", from |-> 2],
  [to |-> 2, tag |-> "Ask", from |-> 1] }
/\ nodes = ( 0 :> [leader |-> TRUE, me |-> 0, vote |-> 0, backers |-> {0, 1}] @@
  1 :> [leader |-> TRUE, me |-> 1, vote |-> 1, backers |-> {1, 2}] @@
  2 :> [leader |-> FALSE, me |-> 2, vote |-> 1, backers |-> {}] )
```

The first line names the step that led here: node 1 took the event `Win`. For a received message, the line says
only `Next`; compare the state with the one before to see which node changed. The variables follow. `0 :> …`
gives a function's value at 0, and `@@` joins such pairs.

Nodes 0 and 1 both lead. Node 0 counts the votes of nodes 0 and 1, and node 1 counts those of nodes 1 and 2.
So node 1 voted twice. Go back to the state in which its first vote disappears:

```text
State 6: <Take(1,[tag |-> "Crash"]) line 14, col 7 to line 16, col 37 of module ElectionCluster>
/\ net = {[to |-> 0, tag |-> "Grant", from |-> 1], [to |-> 1, tag |-> "Ask", from |-> 0]}
/\ nodes = ( 0 :> [leader |-> TRUE, me |-> 0, vote |-> 0, backers |-> {0, 1}] @@
  1 :> [leader |-> FALSE, me |-> 1, vote |-> -1, backers |-> {}] @@
  2 :> [leader |-> FALSE, me |-> 2, vote |-> -1, backers |-> {}] )
```

Here is the cause: node 1 crashed and its `vote` is -1 again, but node 0 still counts it.

This also explains why the protocol works without the bug. Any two majorities share a node, and if that node
votes only once, both elect the same leader.

`tla-rs` explores the states nearest the start first, so no shorter trace leads to a failure, and every step
in this one matters.

## Make sure something happens

An invariant is a safety property: it says what must never happen. A protocol that does nothing never elects two
leaders, so it satisfies `OneLeader`. To show that yours can elect one, claim the opposite. Add this definition to `ElectionCluster.tla`:

```tla
NoLeader == \A p \in Id : ~ nodes[p].leader
```

Add its name in `ElectionCluster.cfg`:

```text
INVARIANT TypeOK OneLeader NoLeader
```

This check should fail, and it does:

```text
Error: Invariant NoLeader is violated.
```

The five states of the trace show the shortest successful election: node 0 campaigns, node 1 grants its vote,
node 0 receives it and wins. Had the check passed, the protocol could never elect a leader.

Do the same for every outcome that your own protocol should reach.

## Make a mistake the check overlooks

In `ElectionNode.tla`, write `>=` instead of `>`, so that half of the nodes count as a majority:

```tla
IsMajority(q) == 2 * Cardinality(q) >= N
```

The check passes, with the same numbers as the correct protocol:

```text
175582 states generated, 16415 distinct states found, 0 states left on queue.
```

Three nodes cannot reveal this mistake, because no node can hold exactly half of three votes. Set `N = 2` too,
and the check fails:

```text
Error: Invariant OneLeader is violated.
```

Each node votes for itself, holds half of the votes and leads.

A check covers its model and nothing more. So check several: the smallest models, and both odd and even numbers
of nodes.

## Choose the bounds

Every further node multiplies the number of states:

| Nodes | Distinct states | Time |
|---:|---:|---|
| 1 | 7 | under a second |
| 2 | 151 | under a second |
| 3 | 16,415 | 2 seconds |
| 4 | 6,210,421 | 5 minutes, on 16 threads |

Start with the smallest model, which answers at once, and add nodes as far as your patience allows.
`--workers auto` uses every processor core:

```sh
tla-rs my-election/ElectionCluster.tla --workers auto
```

No check covers every number of nodes. That takes a proof, the subject of a later chapter.

## When no step is possible

`tla-rs` also reports a state from which no step leads on. To see one, remove `"Crash"` from the local events in
`ElectionNode.tla`:

```tla
LocalEvent == [tag : {"Campaign"}, to : Id] \cup [tag : {"Win"}]
```

```text
Error: Deadlock reached.
```

In the last state of the trace, node 0 leads, every message has arrived, and nothing is left to do. The election
is over, which is no mistake. If your protocol may end, say so in the `.cfg` file:

```text
CHECK_DEADLOCK FALSE
```

If it should run forever, omit this line: a deadlock then means that it is stuck. The complete election passed
without the line, because some node can always crash or campaign again.

## What a passing check means

Every claim holds in every state of this model. A passing check says nothing about

- **other models**, such as one with more nodes;
- **claims you did not make**, such as that every election finds a leader;
- **events you left out**, such as a disk that loses a stored vote;
- **the Rust**, which the next chapters generate and compare.

A last, tiny gap: `tla-rs` recognizes states by a hash, so it could mistake one state for another and skip it.
The report estimates the probability: 1.4E-10 with three nodes, 3.7E-5 with four.

## What comes next

Follow the same routine for your own protocol:

1. Check the smallest model.
2. Claim that your goal is unreachable, and watch that claim fail.
3. Break a rule on purpose, and watch the check catch it.
4. Grow the model.

The next chapter generates the Rust from the checked design.
