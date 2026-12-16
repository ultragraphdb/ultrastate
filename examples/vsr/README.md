# Viewstamped Replication

From the publication to generated Rust:

1. [`paper/`](paper): the publication, the sections in scope, the claims,
   and every departure from the paper.
2. [`spec/`](spec): the replica and cluster specifications in TLA-core, the
   checked models and their results.
3. [`out/`](out): the generated crates, `vsr`, the replica and its cluster,
   and `vsr_check`, their checks against the specification.

Recovery as the paper publishes it can lose a committed operation. The
specification repairs it by keeping the view-number across a crash, and one
model keeps the paper's version, whose check must fail: see
[why the view-number survives a crash](paper/README.md#why-the-view-number-survives-a-crash).

[`../README.md`](../README.md) states the method.
