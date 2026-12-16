# Multi-Paxos: *The Part-Time Parliament*'s multi-decree Parliament

From the publication to generated Rust:

1. [`paper`](paper): the publication, the sections in scope, the claims,
   and every departure from the paper.
2. [`spec`](spec): the TLA+ specification of a legislator and of the
   cluster, and the models checked.
3. [`out`](out): the Rust crate [`paxos_multi`](out/paxos_multi), the
   legislator and the cluster generated from the specification, and the crate
   of their checks against it, [`paxos_multi_check`](out/paxos_multi_check).

The Parliament agrees on a sequence of decrees, one Synod instance for each
decree number, under a president who runs the first phase once for all of
them. The single-decree Synod protocol it builds on is the example
[`../paxos_simple`](../paxos_simple).

[`../../README.md`](../../README.md) states the method.
