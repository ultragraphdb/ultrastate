# Introduction

Distributed protocols fail in ways that tests rarely reach: a message arrives twice, a node restarts
at the wrong moment, two nodes both claim to lead. A model checker finds such failures in the design,
because it tries every order of events within stated bounds. Then someone writes the program by hand,
and the program may differ from the design.

UltraState closes that gap. You write the protocol as a TLA+ specification, and UltraState

1. checks the specification's claims in every state it can reach;
2. generates the protocol's core from it, as a Rust crate;
3. compares the two: from every reachable state, both must reach the same next states.

These results hold within the model's bounds, such as its number of nodes. The generated core performs
no I/O: you write the code that sends messages and stores state.

This book addresses Rust programmers and assumes no knowledge of TLA+.
