# Multi-Paxos: the code

[`paxos_multi`](paxos_multi) is the Rust crate generated from
[`../spec/ParliamentLegislator.tla`](../spec/ParliamentLegislator.tla) under the model of
[`../spec/config/MCParliamentCluster.cfg`](../spec/config/MCParliamentCluster.cfg) (3 legislators, ballots 0–1,
decrees 0–1, decree numbers 0–1). [`paxos_multi_check`](paxos_multi_check), generated with it,
holds its checks against the specification. Both have the layout, the guarantees and the modes of
the [single-decree crates](../../paxos_single/out/README.md), and no line of either is written by
hand:

    gen --multiple_out_files --obligation_budget=700000000 --check_crate \
        --folder_out_name=paxos_multi examples/paxos/paxos_multi/spec \
        examples/paxos/paxos_multi/spec/config/MCParliamentCluster.cfg examples/paxos/paxos_multi/out

The budget is above the default of 200,000,000 because the obligations of `LastVote` alone cover
688,747,536 pairs of legislator and event.

## The checks

`cargo run --release -p paxos_multi_check -- <mode>`, on an Apple Silicon Mac with 16 threads,
2026-12-16 and, for `obligation_steps`, 2026-12-17, each with the verdict `pass`:

| Mode               | Compared with the specification through `tla-rs`               | Time         |
|--------------------|----------------------------------------------------------------|-------------:|
| `alpha`            | Every value of each type of at most 2¹⁶ values                 | under 1 s    |
| `steps`            | 134,869 distinct pairs, all the complete exploration applies   | 13 s         |
| `edges`            | The successors of all 3,058,495 reachable states               | 3 min 22 s   |
| `obligation_steps` | 1,408,735,906 pairs the obligations admit, 320,000 of them random | 7 min 34 s |

`cargo test -p paxos_multi_check` runs `alpha`, and `steps` and `edges` on the first 1,000 states.
It ignores `obligation_steps`: run that mode after a change to the specification or the generator.

`make check-multi-paxos-ballots` generates, builds and checks crates with a ballot for each legislator, which are not
committed: [`../spec/README.md`](../spec/README.md#the-models) says what they add. It writes the result to
`paxos_multi_ballots.exploration.md`.

[`paxos_multi.receipt.md`](paxos_multi.receipt.md) holds the verdict of every check and the hashes of what was checked;
it took 24 min 32 s on 16 threads, 13 min 14 s of them for the obligations and 7 min 34 s for
`obligation_steps`.
