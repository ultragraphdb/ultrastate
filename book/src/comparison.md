# Comparison With Other Approaches

A protocol exists twice: as a design, and as the program that runs. Checking the design finds its
mistakes, but says nothing about the program unless something ties the two together. Each approach
below ties them differently.

| Approach | You write | Who writes the program | What ties it to the design |
|---|---|---|---|
| [A model checker alone](#a-model-checker-alone) | the specification and the program | you | your care |
| [Stateright](#stateright) | the program | you | the checked code also runs |
| [Checking traces](#checking-traces) | the specification and the program | you | the specification must allow each recorded run |
| [Tests from the specification](#tests-from-the-specification) | the specification and the program | you | tests follow the specification's behaviours |
| [Trusted generators](#trusted-generators) | the specification | a generator | trust in the generator |
| [A verified compiler](#a-verified-compiler) | the source program and its proof | a compiler | a proof about the compiler |
| **UltraState** | the specification | a generator | a check compares each generated crate with its specification |

## A model checker alone

[TLC](https://github.com/tlaplus/tlaplus) and `tla-rs` explore every state a TLA+ specification can
reach within a model's bounds. They find design mistakes before any code exists. You then write the
program by hand, and the checker cannot notice when the two diverge.

UltraState takes the same first step, with `tla-rs`, and then generates and checks the program.

## Stateright

[Stateright](https://www.stateright.rs) checks models written in Rust. You write a protocol as Rust
actors, check them, and run the same actors on a real network. You learn no second language, and no gap
opens between two texts, because you write only one.

UltraState separates the design from the program. You pay by learning some TLA+. In return, the
specification

- reads side by side with the paper it follows;
- works with other TLA+ tools, such as TLC and the proof system TLAPS. A proof can cover every number of
  nodes; an exploration cannot;
- ignores how Rust stores and moves data.

UltraState also builds on Stateright: `ultrastate_sweep`, which explores the generated code, began as a
port of it.

## Checking traces

Trace validation records a program's runs and checks that the specification allows them. It suits large
programs that already exist: it found six bugs in the 63,000 lines of C++ of the
[Confidential Consortium Framework](https://arxiv.org/abs/2406.17455v2).
[PObserve](https://p-org.github.io/P/advanced/pobserve/pobserve) checks a service's logs the same way,
against specifications in the language P.

Trace validation covers only the recorded runs, and looks in one direction. It catches a program that
does something forbidden, but not one that never does something it should.

## Tests from the specification

Here the specification drives the program.
[MongoDB](https://arxiv.org/abs/2006.00915v1) turned every behaviour of a specification into a C++ test.
[Mocket](https://gaoyu-cn.github.io/paper/2023-eurosys-mocket.pdf) steers a Java system along the state
graph that TLC wrote. [quint-connect](https://docs.rs/quint-connect) replays traces of a Quint
specification against Rust code, through a driver you write.

These approaches suit programs written by hand. They need a layer that maps the program's state to the
specification's, and they work only while the two stay close.

## Trusted generators

[PGo](https://github.com/distcompiler/pgo) compiles Modular PlusCal, a relative of TLA+, to Go.
[tla-transmutation](https://github.com/bugarela/tla-transmutation) generates Elixir from TLA+. Their
output is correct if the generator is.

UltraState also generates the program, but checks what its generator wrote, crate by crate.

## A verified compiler

[CertiRocq](https://github.com/CertiRocq/certirocq) compiles programs written in the proof assistant
Rocq to C. A machine-checked proof covers its passes, so its output needs no check and its guarantee has
no bounds. UltraState guarantees less. But CertiRocq proves only the translation: you prove in Rocq that
your program does what you want.

## What UltraState adds

- **It compares in both directions.** From every reachable state within the bounds, the generated code
  reaches exactly the specification's next states: none forbidden, none missing.
- **It checks every crate.** UltraState generates the check beside the code, and a failed check names
  the state where the two differ.
- **It runs fast enough to repeat.** The check explores the generated code as compiled Rust. It compares
  all 16,415 states of this book's election in about two seconds.

## When to choose something else

- **Your program already exists.** UltraState generates new code and cannot check yours. Validate
  traces, or derive tests from a specification.
- **You want to write only Rust.** Use Stateright.
- **You want a tool to generate the whole system.** UltraState generates only the protocol's core. You
  write and test the network, storage and timers.
- **You need a guarantee without bounds.** UltraState checks only the sizes it ran on. A proof about the
  specification removes part of that limit, but so far only the single-decree Paxos example has one.

[`RELATED_WORK.md`](https://github.com/ultragraphdb/ultrastate/blob/main/RELATED_WORK.md) describes more
work and links its papers.
