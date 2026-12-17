# Viewstamped Replication: the code

[`vsr`](vsr) is the Rust crate generated from
[`../spec/VsrReplica.tla`](../spec/VsrReplica.tla) under the model of
[`../spec/config/MCVsrCluster.cfg`](../spec/config/MCVsrCluster.cfg) (3 replicas, views 0–1, a log of one entry,
operations 0–1, one crash of each of replicas 1 and 2). [`vsr_check`](vsr_check), generated with
it, holds its checks against the specification. Both have the layout, the guarantees and the modes
of the [single-decree Paxos crates](../../paxos/paxos_single/out/README.md), and no line of either
is written by hand:

    gen --multiple_out_files --check_crate --folder_out_name=vsr examples/vsr/spec \
        examples/vsr/spec/config/MCVsrCluster.cfg examples/vsr/out

## What the calling program must write to disk

A crash keeps the replica's number, its nonce and its view-number, and loses the rest. The crate does no
I/O, so the program that calls `step` keeps them, by this rule:

**After each `step`, compare `view()` and `nonce()` of the new node with the old one's. If either grew,
write it to disk and wait until the write is durable (`fsync`), and only then send the messages of that
step.**

- **If it sends first,** a crash in between makes the replica forget a view it already promised to take
  part in. The group can then lose a committed operation:
  [the paper's notes](../paper/README.md#why-the-view-number-survives-a-crash) give the behaviour. No
  check of these crates sees this mistake, since the model takes a step and its messages as one.
- **The view-number** grows when the replica enters a later view, by a view change or a recovery. No
  client operation changes it, so normal operation writes nothing.
- **The nonce** grows at each recovery, in the step of the event `Crash`, and must never repeat.
- **A replica that has lost this data** must not rejoin under its number.

## Known limitations

This is an example of the generator on the paper's protocol, not a production implementation.

- **Fixed group.** The group has 3 replicas; none can be added, removed or replaced (§7 is out of scope).
- **Small bounds.** The crate holds views 0–1 and a log of one entry. At a bound, the event changes nothing.
- **Few crashes.** Only replicas 1 and 2 crash, once each. No model crashes a replica twice, or combines
  crashes of two replicas with two view changes
  ([the models](../spec/README.md#models)).
- **State in memory.** A crashed replica's log survives only in the others. If a second replica crashes
  before the first has recovered, neither can recover, and the group stops for good: a recovery needs the
  answers of two replicas whose status is normal.
- **No progress claims.** The checks cover safety alone, not that an operation commits or a view change ends.
- **No client handling, state transfer or efficient recovery** (§2.3, §5).
  [The paper's notes](../paper/README.md#sections-in-scope) list all that is left out.

## The checks

`cargo run --release -p vsr_check -- <mode>`, on an Apple Silicon Mac with 16 threads, 2026-12-16,
each with the verdict `pass`:

| Mode               | Checks                                                                        | Time      |
|--------------------|-------------------------------------------------------------------------------|----------:|
| `alpha`            | Every value of each type of at most 2¹⁶ values                                | under 1 s |
| `obligation_steps` | `step` against `Step` on the pairs the obligations admit                      | 2 s       |
| `steps`            | `step` against `Step` on 10,150 distinct pairs, all the complete exploration of 18,182,118 states applies | 1 min 4 s |
| `edges`            | The successors of all 18,182,118 reachable states                             | 14 min 27 s |

`cargo test -p vsr_check` runs `alpha`, and `steps` and `edges` on the first 1,000 states. It ignores
`obligation_steps`: run that mode.

Crates of the other models are not committed. These targets generate, build and check them, except
the first, which checks the committed crates:

    make receipt-vsr       # every check and the bug control; writes vsr.receipt.md
    make receipt-vsr-log   # the same checks with a log of two entries; writes vsr_log.receipt.md
    make check-vsr-paper   # the published recovery; fails unless CommittedSurvives is violated
    make check-vsr-views   # two view changes, with a crash of replica 0

The last two write their results to `vsr_paper.exploration.md` and `vsr_views.exploration.md`.

[`../spec/README.md`](../spec/README.md) holds the results of each model.

[`vsr.receipt.md`](vsr.receipt.md) and [`vsr_log.receipt.md`](vsr_log.receipt.md) hold the verdict of
every check and the hashes of what was checked. On 16 threads the first took 10 min 25 s and 8.3 GB of
memory, 9 min 13 s of them for `tla-rs`'s search, which compares the successor sets; the second took
2 min 13 s and 7.0 GB.
