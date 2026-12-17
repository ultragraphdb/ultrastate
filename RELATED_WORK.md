# Related work

UltraState generates the core of a protocol as Rust from a TLA+ specification. It then holds the
generated code to the specification within the model's bounds. For every reachable state, the
generated code and the specification must have the same set of successor states, compared through an
injective map α from Rust values to TLA+ values. That makes α a bisimulation between the two
reachable state graphs. Every property the model checker established on the specification then holds
for the generated code within those bounds: invariants, refinement mappings and temporal properties.

The work below shares parts of this approach. None of the work our search found both generates the
code and checks the two state graphs for equality.

## Code generated from the specification, generator trusted

**PGo** compiles Modular PlusCal to Go, one goroutine per PlusCal process, with the aim of preserving
the specification's semantics. The generated program is correct if the compiler is. Nothing compares
the program's state graph with TLC's.

- [Compiling Distributed System Models with PGo, ASPLOS 2023](https://www.cs.ubc.ca/~bestchai/papers/asplos23-pgo.pdf)
- [PGo repository](https://github.com/distcompiler/pgo)

**tla-transmutation**, by Gabriela Moreira, generates Elixir code from a TLA+ specification parsed by
Apalache, and generates white-box and black-box tests from it. Here too the code is correct if the
generator is.

- [tla-transmutation repository](https://github.com/bugarela/tla-transmutation)

## Traces of hand-written code checked against the specification

**Trace validation** checks that traces recorded from an implementation are behaviours of the TLA+
specification. The Confidential Consortium Framework applies it to a 63k-line C++ system. It found
six bugs and runs in CI. The check goes one way, implementation behaviours into specification
behaviours, and covers only the traces the tests produce.

- [Validating Traces of Distributed Programs Against TLA+ Specifications](https://arxiv.org/pdf/2404.16075)
- [Smart Casual Verification of the Confidential Consortium Framework, NSDI 2025](https://arxiv.org/abs/2406.17455v2)

**PObserve** checks a service's logs against specifications in AWS's P language. It parses each log
line into an event and feeds the events to monitors that encode global invariants, in testing or in
production. Like trace validation it checks one direction, on the behaviours the logs record.

- [PObserve documentation](https://p-org.github.io/P/advanced/pobserve/pobserve)

## The specification's state space drives tests of hand-written code

**MongoDB Realm Sync** enumerates every behaviour of a TLA+ specification and generates a C++ unit
test from each. The tests reach full branch coverage of the specified algorithm. The enumeration is
exhaustive within the bounds. Each behaviour becomes a test; there is no claim that the two state
graphs are equal.

- [eXtreme Modelling in Practice, PVLDB 2020](https://arxiv.org/abs/2006.00915v1)
- [Conformance Checking at MongoDB](https://mongodb.com/blog/post/built-mongodb-queenly)

**Mocket** has TLC write the state graph of a TLA+ specification. It adds shadow variables to a Java
implementation through annotations, then drives the implementation along the graph's edges and
compares states. It found three previously unknown bugs.

- [Model Checking Guided Testing for Distributed Systems, EuroSys 2023](https://gaoyu-cn.github.io/paper/2023-eurosys-mocket.pdf)
- [Review by Murat Demirbas](https://muratbuffalo.blogspot.com/2023/08/model-checking-guided-testing-for.html)

**quint-connect** tests Rust code against a specification in Quint, a typed dialect of TLA+. Quint
generates traces from the specification, and a driver written by hand replays each trace against the
implementation and reports where the two diverge. The traces are samples of the specification's
behaviours.

- [quint-connect crate](https://docs.rs/quint-connect)
- [Announcement](https://quint-lang.org/posts/quint_connect)

Both papers conclude that model-based testing works only when the model stays close to the
implementation. Generated code is as close as it can be.

## Bisimulation as the criterion for code generation, outside TLA+

**Blech, Glesner and Leitner** prove in Isabelle/HOL that a generator from Statecharts to Java
preserves behaviour, with bisimulation as the equivalence. They prove the generator for all inputs.

- [Formal Verification of Java Code Generation from UML Models](http://jblech.de/2005-Fujaba-BlechGlesnerLeitner.pdf)

**Kundu, Lerner and Gupta** validate each run of a high-level synthesis tool: they infer a
bisimulation relation between the tool's input and output. They check the tool's output, not the
tool. UltraState's check is of this kind.

- [Validating High-Level Synthesis](https://cseweb.ucsd.edu/~lerner/papers/hls.pdf)

## A compiler proved correct

**CertiRocq** compiles programs written in the proof assistant Rocq to C. Since December 2026 a
machine-checked proof covers every pass: if a well-typed program evaluates to a value, the generated C
code returns the same value, unless the garbage collector runs out of memory and aborts. A second
theorem connects it to the verified C compiler CompCert, down to assembly. The proof leaves out the
step that reads the Rocq term, written in OCaml, and primitives replaced by C functions, such as
machine integers.

The proof holds for every program the theorem covers, so it needs no check of each output and has no
bounds. UltraState checks each generated crate instead, within the model's bounds, and trusts `rustc`.
The two also start from different places:

- **The source.** CertiRocq compiles a functional program that runs to a result. That the program is
  right is a separate proof in Rocq. UltraState starts from a TLA+ specification of a distributed
  protocol, whose claims a model checker checks without a hand-written proof.
- **The output.** CertiRocq's C code keeps its values in a garbage-collected heap, and the theorem
  assumes that the collector meets its specification. UltraState's core is one step of a node, and
  allocates nothing.

AI agents wrote much of CertiRocq's recent code and proofs. The author's account of three new compiler
passes shows why the check matters: the agents' first versions were wrong, and the attempt to prove
them produced the counterexamples. What remains to trust there is "the statement of the theorem, the
semantics of the target code, and the proof checker". For UltraState it is the specification, the
bounds, `tla-rs` and `rustc`.

- [The CertiRocq Verified Compiler, Zoe Paraskevopoulou, 2026](https://zoep.github.io/blog/2026/12/04/certirocq-verified-compiler/)
- [CertiRocq repository](https://github.com/CertiRocq/certirocq)

## State counts compared with TLC

**fmspec** translates its own intermediate language into TLA+ and compares its results with TLC's
dump of every reachable state. The translation goes from the tool to TLA+, the reverse of
UltraState's.

- [fmspec pull request #7](https://github.com/takahashim/fmspec/pull/7)

## What UltraState adds, and what it leaves open

- **Generated, not hand-written.** The code comes from the specification, so it stays as close to
  the model as model-based testing needs.
- **Equal in both directions.** Each reachable state has the same successor set in the code and in
  the specification. Containment in one direction, as in trace validation, is not enough for
  temporal properties.
- **Cheap enough for CI.** `ultrastate_sweep` explores the generated code as compiled Rust, so the
  exploration takes seconds where a general TLA+ checker takes minutes.

Like MongoDB's and Mocket's results, the equivalence holds within the bounds checked. Beyond them it
rests on the generator translating each TLA+ construct correctly. That is an argument, not a proof.
A proof would need the generator's rules verified, as Blech, Glesner and Leitner did for Statecharts
and CertiRocq does for Rocq programs.
