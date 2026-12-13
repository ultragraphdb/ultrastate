# Single-decree Paxos: *The Part-Time Parliament*'s Synod protocol

From the publication to generated Rust:

1. [`paper/`](paper): the publication, the sections in scope, the claims,
   and every departure from the paper.
2. [`spec/`](spec): the TLA+ specification of a priest and of the cluster,
   and the model checked.
3. [`code/`](code): the Rust crate `ultrastate_example_paxos_part_time_parliament`, which will hold
   the generated core, its traceability table, its receipt and its
   back-to-back tests.

The multi-decree Parliament, Multi-Paxos, is the example
[`../paxos_multi`](../paxos_multi).

[`../README.md`](../README.md) states the method.
