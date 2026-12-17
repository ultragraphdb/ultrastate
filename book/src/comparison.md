# Comparison With Other Approaches

A protocol exists twice: as a design and as a running program. Checking the design finds its mistakes,
but says nothing about the program unless something ties the two together. Each approach below ties them
differently.

| Approach | You write | Who writes the program | What ties it to the design |
|---|---|---|---|
| [A model checker alone](#a-model-checker-alone) | the specification and the program | you | your care |
| [Stateright](#stateright) | the program | you | the checked code also runs |
| [Checking traces](#checking-traces) | the specification and the program | you | the specification must allow each recorded run |
| [Tests from the specification](#tests-from-the-specification) | the specification and the program | you | tests follow the specification's behaviours |
| [Trusted generators](#trusted-generators) | the specification | a generator | trust in the generator |
| [A verified compiler](#a-verified-compiler) | the source program and its proof | a compiler | a proof about the compiler |
| [**UltraState**](#how-ultrastate-differs) | the specification | a generator | a check compares each generated crate with its specification |

## A model checker alone

[TLC](https://github.com/tlaplus/tlaplus) and `tla-rs` explore every state a TLA+ specification can
reach within a model's bounds, and find design mistakes before any code exists. You then write the
program by hand, and the checker cannot notice when the two diverge.

UltraState also starts with `tla-rs`, but then generates and checks the program.

## Stateright

[Stateright](https://www.stateright.rs) checks models written in Rust. You write a protocol as Rust
actors, check them, and run the same actors on a real network. You learn no second language, and design
and program cannot diverge, because they are one text.

UltraState separates the two. You learn some TLA+; in return, the specification

- reads side by side with the paper it follows;
- works with other TLA+ tools, such as TLC and the proof system TLAPS. A proof can cover every number of
  nodes; an exploration cannot;
- ignores how Rust stores and moves data.

UltraState builds on Stateright: `ultrastate_sweep`, which explores the generated code, began as a port
of it.

## Checking traces

Trace validation records a program's runs and checks that the specification allows them. It suits large
existing programs: it found six bugs in the 63,000 lines of C++ of the
[Confidential Consortium Framework](https://arxiv.org/abs/2406.17455v2).
[PObserve](https://p-org.github.io/P/advanced/pobserve/pobserve) checks a service's logs the same way,
against specifications in the language P.

Trace validation covers only the recorded runs, and only one direction: it catches a program that does
something forbidden, but not one that never does what it should.

## Tests from the specification

Here the specification drives the program.
[MongoDB](https://arxiv.org/abs/2006.00915v1) turned every behaviour of a specification into a C++ test.
[Mocket](https://gaoyu-cn.github.io/paper/2023-eurosys-mocket.pdf) steers a Java system along the state
graph that TLC wrote. [quint-connect](https://docs.rs/quint-connect) replays traces of a Quint
specification against Rust code, through a driver you write.

These approaches suit handwritten programs. They need a layer that maps the program's state to the
specification's, and work only while the two stay close.

## Trusted generators

[PGo](https://github.com/distcompiler/pgo) compiles Modular PlusCal, a relative of TLA+, to Go.
[tla-transmutation](https://github.com/bugarela/tla-transmutation) generates Elixir from TLA+. Their
output is correct if the generator is.

UltraState also generates the program, but checks every crate its generator writes.

## A verified compiler

[CertiRocq](https://github.com/CertiRocq/certirocq) compiles programs written in the proof assistant
Rocq to C. A machine-checked proof covers its passes, so its output needs no check and its guarantee has
no bounds. UltraState guarantees less. But CertiRocq proves only the translation: you still prove in Rocq
that your program does what you want.

## How UltraState differs

### Start with a specification, prove it later

Young protocols change often. Proofs take time, and a changed design can break them. So UltraState
follows engineering practice and lets the proof wait:

1. **Specify** a first version. The model checker finds design mistakes before any code exists.
2. **Generate** the Rust, and check it against the specification.
3. **Improve** the specification: add a message, repair a flaw, try more nodes. Then generate and check
   again. Nobody edits the generated Rust, so the two never drift apart.
4. **Prove** the specification once the protocol is mature and stable.

From step 2 on, you have working Rust and know what each round has shown about it. The proof adds to these
results. It changes neither the specification nor the generated code, so it also covers the crate you
already run.

The four consensus protocols in the examples took this path: first a generated and checked crate, then
the proof.

### Three stages from design to Rust

With a specification and a proof, UltraState reaches verified Rust in three stages:

| Stage | Shows | Covers |
|---|---|---|
| 1. **Check** the specification | Its claims hold in every state it can reach | the bounds you choose, such as three nodes and two ballots |
| 2. **Prove** the specification | Its claims always hold | every size the proof's assumptions allow, such as any odd number of nodes and any number of ballots |
| 3. **Compare** the Rust | It does exactly what the specification says | every node state and event at the crate's size, reachable or not |

**Stage 1 finds mistakes fast.** The model checker, `tla-rs`, tries every order of events within the bounds
and shows the steps that lead to a failure. Beyond the bounds, it shows nothing.

**Stage 2 removes the bounds.** You write a proof, and the proof system TLAPS checks it. The proof covers
the specification, not the Rust.

**Stage 3 carries the proof over to the Rust.** The proof holds for every size its assumptions allow, the
crate's included, and at that size the Rust does what the specification says. So the proved claims hold for
the Rust too. A crate for five nodes needs its own comparison, but no new proof.

Without stage 2, the claims still hold for the Rust within the bounds checked.

The proof carries over on two conditions: the program around the core follows a few rules, such as storing
a node's state before sending its messages, and the tools work correctly.
[Why the proof holds for the Rust](https://github.com/ultragraphdb/ultrastate/blob/main/docs/PROOF_TRANSFER.md)
lists the rules and everything you must trust.

### A comparison for every crate

- **It looks in both directions.** From every reachable state within the bounds, the generated code
  reaches exactly the specification's next states: none forbidden, none missing.
- **It checks the output, not the generator.** UltraState generates a check with each crate, and a failed
  check names the state where the two differ.
- **It runs fast enough to repeat.** The check runs compiled Rust, and compares all 16,415 states of this
  book's election in about two seconds.

---

[`RELATED_WORK.md`](https://github.com/ultragraphdb/ultrastate/blob/main/RELATED_WORK.md) covers more work
and links the papers.
