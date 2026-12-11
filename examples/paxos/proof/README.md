# Paxos: the proof

A Lake package, `Paxos`, on the toolchain `UltrastateGraph` pins, and
depending on `UltrastateGraph` (`crates/ultrastate_graph/lean/`) alone.
It holds:

- the protocol's node written in `Core`, each definition naming the paper
  section it implements (`#[ref = "…"]`);
- the cluster of nodes over the library's network model;
- the claims of [`../paper/README.md`](../paper/README.md), proved over
  every reachable cluster, each depending on Lean's standard axioms only;
- the obligations of every function, discharged;
- the bounds the cluster is explored within.

`lake build` checks the proofs. `lake exe emit` writes
[`../code/`](../code).

Status:

| Part                    | Where                                                  | State                                                                                                                                                         |
|-------------------------|--------------------------------------------------------|---------------------------------------------------------------------------------------------------------------------------------------------------------------|
| The priest node         | [`Paxos/Synod.lean`](Paxos/Synod.lean)                 | Written: the `Core` program `synod n` for 1 to 7 priests (`family`), its chart, the machine, and the deliberate bug (`buggy`)                                 |
| Its tests               | [`PaxosTest/SynodTest.lean`](PaxosTest/SynodTest.lean) | `Core.check` and `Machine.check` accept it; a scripted run among three priests chooses one decree; the deliberate bug records a vote the correct node refuses |
| Obligations             |                                                        | Not yet discharged                                                                                                                                            |
| Cluster, claims, bounds |                                                        | Not yet written                                                                                                                                               |

Tasks 8.3 and 9.2 of `add-core-generation`.
