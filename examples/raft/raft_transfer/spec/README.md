# The specification

- `RaftTransfer.tla`: one server's part in a handover: `Step(s, e)` takes the server and an event to the next server
  and the message it sends.
- `RaftTransferCluster.tla`: `N` servers and the network between them, beside a core that may report anything, with
  the histories `begun` and `held`, and the claims.
- [`config`](config): the models, each a module and its configuration.

[`../paper/README.md`](../paper/README.md) lists the claims and every departure from the source.

## The models

| Model | Bounds | What it is for | Result | Distinct states |
|---|---|---|---|---:|
| `MCRaftTransferCluster` | 2 servers, terms 0–2 | The committed crates and every check of them | no error | 59,535 |
| `MCRaftTransferClusterServers` | 3 servers, terms 0–1 | A server that is neither leader nor target | no error | 43,062,278 |
| `MCRaftTransferClusterBuggy` | As the first, `Buggy = TRUE` | The deliberate bug | `EndsWithItsTerm` violated | 46 |
| `MCRaftTransferClusterControl` | The same, without the claims | The bug control of the check crate |  |  |

The generated Rust explored `MCRaftTransferClusterServers`. `tla-rs` checked the others but the control, and TLC found
the same states, steps and depths: [`expected.tsv`](../../../../conformance/expected.tsv) records them.

## Running

With `tla-rs` at commit `f1f6c66`, from `config/`:

```sh
tla-rs MCRaftTransferCluster.tla -config MCRaftTransferCluster.cfg --library ..
tla-rs MCRaftTransferClusterBuggy.tla -config MCRaftTransferClusterBuggy.cfg --library ..
```
