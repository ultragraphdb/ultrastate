# Viewstamped Replication

From the publication to a Lean proof to generated Rust, in three folders:

1. [`paper/`](paper): the publication, the sections in scope, the claims
   to prove, and every departure from the paper.
2. [`proof/`](proof): the Lean package `Vsr`, which holds the protocol in
   `Core`, its theorems, its obligations and its bounds.
3. [`code/`](code): the Rust crate `ultrastate_example_vsr`, which holds the
   generated core, its traceability table, its receipt and its
   back-to-back tests.

Read them in that order. [`../README.md`](../README.md) states the method.
