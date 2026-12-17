# The specification

- `RaftSessions.tla`: one server's table of clients: `Step(s, e)` takes the server and an event to the next server and
  the message it sends.
- `RaftSessionsCluster.tla`: `N` servers and the network between them, with the histories `log`, `ran`, `skipped` and
  `agreed`, and the claims.
- [`config`](config): the models, each a module and its configuration.
- [`lib`](lib): `BoundedSeq`, copied unchanged from `crates/ultrastate_tla/tla/`.

[`../paper/README.md`](../paper/README.md) lists the claims and every departure from the source.

## The models

| Model | Bounds | What it is for | Result | Distinct states |
|---|---|---|---|---:|
| `MCRaftSessionsCluster` | 2 servers, 2 clients, 1 command each, logs of 2 entries | The committed crates and every check of them | no error | 1,105,900 |
| `MCRaftSessionsClusterLog` | 2 servers, 1 client, 2 commands, logs of 3 entries | An old command after a newer one | no error | 45,422,268 |
| `MCRaftSessionsClusterBuggy` | As the first, `Buggy = TRUE` | The deliberate bug | `RunsOnce` violated | 477 |
| `MCRaftSessionsClusterControl` | The same, without the claims | The bug control of the check crate |  |  |

The generated Rust explored `MCRaftSessionsClusterLog`. `tla-rs` checked the others but the control, and TLC found the
same states, steps and depths: [`expected.tsv`](../../../../conformance/expected.tsv) records them.

## Running

With `tla-rs` at commit `f1f6c66`, from `config/`:

```sh
tla-rs MCRaftSessionsCluster.tla -config MCRaftSessionsCluster.cfg --library .. --library ../lib
tla-rs MCRaftSessionsClusterBuggy.tla -config MCRaftSessionsClusterBuggy.cfg --library .. --library ../lib
```
