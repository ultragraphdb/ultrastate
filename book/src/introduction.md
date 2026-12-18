# Introduction

This book shows how to specify a distributed protocol in TLA+, generate the protocol's core as Rust from that
specification, and verify that the generated code does exactly what the specification says. You never write or edit
the protocol's logic in Rust: you write the specification, a model checker examines every order of events it allows,
and UltraState generates the crate and checks it against the specification.

The book proceeds in four parts, each building on the one before:

- **[A First Protocol](getting-started.md)** takes a small leader election through every step. You write its
  specification from an empty file, check the design, generate the crate, compare it with the specification, and run
  it as a program on three nodes.
- **[Concepts](how-the-comparison-works.md)** explains what those steps rest on: how the comparison decides that the
  Rust and the specification agree, and why a proof about the specification then holds for the Rust as well.
- **[Protocols From Papers](why-agreement-is-hard.md)** derives consensus from first principles, then turns four
  published protocols, Paxos, Multi-Paxos, Raft and Viewstamped Replication, into specifications and checked crates,
  and finds a flaw in the paper on Viewstamped Replication.
- **[How Far the Guarantee Reaches](close-the-gaps.md)** examines what the models leave out on the way to production,
  and how a proof removes their bounds.

[Comparison With Other Approaches](comparison.md) places UltraState among related tools and can be read at any point.

Distributed protocols fail in unexpected ways, for example after two crashes in sequence, or when a message arrives
long after its sender gave up on it. Tests rarely reach such orders of events. A model checker reaches them, since it tries every order of
events within the bounds you set, and [a later chapter](viewstamped-replication.md) finds the flaw in Viewstamped
Replication this way in 72 seconds, among 60 million states. A checked design is not enough, however, as long as the
program is written by hand, because hand-written implementations of a correct design still contain subtle bugs. In
2026, Antithesis reported bugs in every implementation of [Raft](raft.md) it had tested, although Raft was designed
above all to be understandable. Code that a machine generates from the checked design, and then verifies against it,
aims to remove this second source of bugs entirely, so that the program is as correct as the design it comes from.

This is no new idea. Avionics has long moved toward model-based engineering, in which engineers design and verify a
model and a qualified code generator writes the flight software from it. Airbus builds its flight-control software this
way with SCADE, and DO-178C, the standard for airborne software, has a supplement for model-based development. The
industry took this route because generated code avoids the errors of hand-written code, and on average proves safer.
UltraState brings the same approach to distributed protocols, with one difference: instead of trusting a qualified
generator, it checks every crate the generator writes.

UltraState does this in three steps. You write the protocol in TLA+, and UltraState

1. checks the specification's claims in every state the model can reach;
2. generates the protocol's core from the specification, as a Rust crate;
3. compares the two, requiring that from every reachable state both reach the same next states.

These results hold within the model's bounds, such as its number of nodes, and the last part shows how a proof lifts
those bounds. The generated core performs no I/O: the code that sends messages and stores state is yours to write, and
the book states the rules it has to follow.

The book is written for engineers who know Rust and have met formal methods, but who may not know TLA+. It introduces
TLA+ as the protocols need it, and for every check it states what the check establishes and what it leaves open.
