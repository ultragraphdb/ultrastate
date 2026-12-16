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

A crash keeps the replica's number, its nonce and its view-number. An implementation writes the
view-number to disk whenever it grows, before it sends a message of the new view:
[the paper's notes](../paper/README.md#why-the-view-number-survives-a-crash) give the reason.

## The checks

`cargo run --release -p vsr_check -- <mode>`, on an Apple Silicon Mac with 16 threads, 2026-12-16,
each with the verdict `pass`:

| Mode               | Checks                                                                        | Time      |
|--------------------|-------------------------------------------------------------------------------|----------:|
| `alpha`            | Every value of each type of at most 2¹⁶ values                                | under 1 s |
| `obligation_steps` | `step` against `Step` on the pairs the obligations admit                      | 2 s       |
| `steps`            | `step` against `Step` on 10,150 distinct pairs, all the complete exploration of 18,182,118 states applies | 1 min 4 s |

`edges`, which compares the successors of every reachable state with the specification's, has not
run to its end on these crates. `cargo test -p vsr_check` runs `alpha`, `obligation_steps`, and
`steps` and `edges` on the first 1,000 states.

Crates of the other models are not committed. These targets generate, build and check them, except
the first, which checks the committed crates:

    make receipt-vsr       # every check and the bug control; writes vsr.receipt.md
    make receipt-vsr-log   # the same checks with a log of two entries; writes vsr_log.receipt.md
    make check-vsr-paper   # the published recovery; fails unless CommittedSurvives is violated
    make check-vsr-views   # two view changes, with a crash of replica 0

[`../spec/README.md`](../spec/README.md) holds the results of each model.

Status: no receipt is written yet. The receipts and the review of the traceability table are task
9.2 of [`add-tla-generation`](../../../openspec/changes/add-tla-generation/tasks.md).
