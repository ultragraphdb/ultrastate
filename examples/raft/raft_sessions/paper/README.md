# Raft's duplicate requests: the source

- The paper: Diego Ongaro and John Ousterhout, *In Search of an Understandable Consensus Algorithm* (extended
  version), 2014, in [`../../raft_core/paper`](../../raft_core/paper/raft.pdf).
- The dissertation: Diego Ongaro, *Consensus: Bridging Theory and Practice*, PhD dissertation, Stanford University,
  2014. It is [published by its author](https://github.com/ongardie/dissertation) and not copied here.

## Sections in scope

| Section | Content |
|---|---|
| Paper, §8 | Clients assign a serial number to every command; the state machine tracks the latest serial number of each client |
| Dissertation, §6.3 | The same, with sessions and the state a snapshot must carry |

Out of scope: registering a client and expiring its session (§6.3), and a client with several commands under way.

## Claims to prove

| Where | Claim |
|---|---|
| §8: a command is not executed a second time | `RunsOnce`: no command takes effect at two indices |
| §6.3: the servers agree on what is a duplicate | `SameEffect`: an entry that takes effect on one server is skipped by none |
| None | `NothingLost`: an entry is skipped only if one of the same client with the same or a higher number took effect before it |

Each is an invariant of [`../spec/RaftSessionsCluster.tla`](../spec/RaftSessionsCluster.tla), under the premise
`agreed`: so far, every server applied the same command at an index.

## State kept across a crash

None. A server that restarts begins with an empty table and applies the log again, or takes a saved state, which the
model shows as a `Snapshot` a server sends itself.

## The deliberate bug

A snapshot arrives without the table (`Buggy` in [`../spec/RaftSessions.tla`](../spec/RaftSessions.tla)): the server
takes over the state but forgets which commands it contains, and runs one of them again. `RunsOnce` must fail, and
does after 477 states.

## Departures from the source

A departure not listed here is a defect of the model.

| Source | Model | Reason |
|---|---|---|
| Raft delivers the committed entries | The local event `Apply`, with any command. `agreed` records whether all servers got the same one | The core is specified and proved on its own |
| The response to the latest command is stored and repeated | Only `run`: whether to run the command or to repeat the answer. The program keeps the answers | The claims concern which commands run, not what they return |
| Any number of clients, which register and expire (§6.3) | `Client` is `0..MaxClient`, known from the start | A domain is bounded; a fixed set needs no session |
| Serial numbers are unbounded | `Serial` is `1..MaxSerial` | A domain is bounded |
| A log is unbounded | `Index` is `0..MaxIndex`. An `Apply` at `MaxIndex` changes nothing | A domain is bounded |
| A snapshot holds the state of the state machine | The index and the table | The rest of the state does not decide which command runs |
| A server sends a snapshot to one that lags, and saves its own | One event, `Ship`, at any time and to any server, itself included | Safety must not depend on when a snapshot is taken |
