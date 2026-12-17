# The specification

- `RaftReads.tla`: one server's part in a read: `Step(s, e)` takes the server and an event to the next server and the
  messages it sends.
- `RaftReadsCluster.tla`: `N` servers and the network between them, beside a core that may report anything, and the
  first two claims.
- `RaftReadsFresh.tla`: the same servers beside a core of which only its promises remain, `Promised`, and the claim
  `ReadsAreFresh`.
- [`config`](config): the models, each a module and its configuration.
- [`lib`](lib): `BoundedSeq`, copied unchanged from `crates/ultrastate_tla/tla/`.

[`../paper/README.md`](../paper/README.md) lists the claims and every departure from the source.

## The models

| Model | Bounds | What it is for | Result | Distinct states |
|---|---|---|---|---:|
| `MCRaftReadsCluster` | 3 servers, terms 0–1, 1 read | The committed crates and every check of them | no error | 79,507 |
| `MCRaftReadsClusterTerms` | 2 servers, terms 0–2, 2 reads | Reads after a change of term | no error | 240,100 |
| `MCRaftReadsClusterBuggy` | As the first, `Buggy = TRUE` | The deliberate bug | `MajorityWasStillThere` violated | 23 |
| `MCRaftReadsClusterControl` | The same, without the claims | The bug control of the check crate |  |  |
| `MCRaftReadsFresh` | 3 servers, terms 0–2, indices 0–2, 1 read | Reads beside the promises of the core; no code is generated from it | no error | 329,837 |
| `MCRaftReadsFreshBuggy` | The same, `Buggy = TRUE` | The deliberate bug | `ReadsAreFresh` violated | 1,147 |

The generated Rust explored `MCRaftReadsClusterTerms`. `tla-rs` checked the others but the control, and TLC found the
same states, steps and depths: [`expected.tsv`](../../../../conformance/expected.tsv) records them.

## Running

With `tla-rs` at commit `f1f6c66`, from `config/`:

```sh
tla-rs MCRaftReadsCluster.tla -config MCRaftReadsCluster.cfg --library .. --library ../lib
tla-rs MCRaftReadsClusterBuggy.tla -config MCRaftReadsClusterBuggy.cfg --library .. --library ../lib
```
