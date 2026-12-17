# Modules the specification imports

| Module       | Source                                                                                  | License    |
|--------------|-----------------------------------------------------------------------------------------|------------|
| `BoundedSeq` | [`crates/ultrastate_tla/tla/BoundedSeq.tla`](../../../../../crates/ultrastate_tla/tla/BoundedSeq.tla), copied unchanged | Apache-2.0 |

`BSeq(S, n)` is the set of sequences over `S` of length at most `n`. The generator types a `BSeq` by name and refuses
one whose definition differs from the canonical module.
