# Raft

From the publication to generated Rust:

1. [`paper/`](paper): the publication, the sections in scope, the claims,
   and every departure from the paper.
2. [`spec/`](spec): the server and cluster specifications in TLA-core, the
   models `tla-rs` checks, and their results.
3. [`out`](out): the Rust crate `ultrastate_example_raft`, which will hold
   the generated core, its traceability table, its receipt and its
   back-to-back tests.

[`../README.md`](../README.md) states the method.
