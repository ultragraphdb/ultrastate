# Multi-Paxos: *The Part-Time Parliament*'s multi-decree Parliament

From the publication to generated Rust:

1. [`paper/`](paper): the publication, the sections in scope, the claims,
   and every departure from the paper.
2. [`code/`](code): the Rust crate `ultrastate_example_paxos_multi`, which
   will hold the generated core, its traceability table, its receipt and its
   back-to-back tests.

The Parliament agrees on a sequence of decrees, one Synod instance for each
decree number, under a president who runs the first phase once for all of
them. The single-decree Synod protocol it builds on is the example
[`../paxos_part_time_parliament`](../paxos_part_time_parliament).

[`../README.md`](../README.md) states the method.
