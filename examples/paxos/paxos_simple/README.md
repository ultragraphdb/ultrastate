# Single-decree Paxos: *The Part-Time Parliament*'s Synod protocol

From the publication to generated Rust:

1. [`paper`](paper): the publication, the sections in scope, the claims,
   and every departure from the paper.
2. [`spec`](spec): the TLA+ specification of a priest and of the cluster,
   and the model checked.
3. [`out`](out): the Rust crate [`paxos_single`](out/paxos_single), the priest
   generated from the specification. Its traceability table, its receipt and
   its back-to-back tests are still to come.

The multi-decree Parliament, Multi-Paxos, is the example
[`../paxos_multi`](../paxos_multi).

[`../../README.md`](../../README.md) states the method.
