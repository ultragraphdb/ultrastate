> **Superseded** by [`add-tla-generation`](../2026-12-16-add-tla-generation/) on
> 2026-12-11. Groups 1–5 are built: the Lean library (`Core`, charts,
> obligations, the emitter) and the explorer `ultrastate_sweep`. Groups 6–11
> will not be built. The Lean library, `examples/*/proof`, the Lean spike
> and the Lean CI job were removed on 2026-12-11; commit `427604d` is the
> last to hold them. `ultrastate_sweep` stays. What
> carries over is listed in
> [`add-tla-generation/carried-over.md`](../2026-12-16-add-tla-generation/carried-over.md).

## Context
An algorithm's or a protocol's core is where correctness matters most and
testing reaches least: a replication protocol's view change, a log's
recovery, a cache's consistency. longshore, `ultrastate_graph`'s first user,
checks such cores today with stateright and its own explorer, within
bounds, over hand-written code.
This change makes the core *generated*: written once in Lean, its theorems
proved there, and the Rust that ships generated from it.

The intent, as stated by the change's owner: **generate the entire
algorithm or core from the proved Lean model to a safe Rust implementation
that is correct by construction through its equivalence to the Lean model,
and explored to be safe within its explicit bounds.**

What exists:

- `ultrastate_graph` (archived `add-statechart`, contract S0 to S6): a
  statechart declared once in Rust, its dispatch, its graph as data, its
  drawing, its coverage counters.
- stateright (the fork `marvin-hansen/stateright`) and longshore's explorer
  (in the longshore repository),
  which explore real code within bounds.
- The spike `bench/spikes/lean_refinement/` (2026-12-09): a flat chart of
  two states written in Lean, its theorems proved for every run (only
  Lean's standard axioms), its Rust declaration generated from Lean, and
  every step stateright explored (136,124) replayed by the compiled Lean
  model with no mismatch; a deliberate bug gave 1,712 mismatches, the first
  at the step where it shows. A first version passed while exploring 2,071
  of those steps: stateright stops once each `sometimes` property has an
  example. The spike's guards and actions were hand-written; this change
  generates them too.

## Where the idea comes from
The idea is not new, and this change takes it from where it has been
proved in service.

- **Model-based engineering in avionics.** Flight software moved from
  hand-written code to code generated from models because a code generator
  can be qualified once, while every hand-written line has to be verified
  every time. SCADE (from the synchronous languages Esterel and Lustre of
  the 1980s; today Ansys SCADE Suite) generates C from models of dataflow
  and state machines, and its generator, KCG, is qualified under DO-178B
  and DO-178C as a development tool at the highest software level, A;
  Airbus has used SCADE-generated code in its fly-by-wire software. The
  standards made this a method: DO-178C with its supplements DO-330 (tool
  qualification), DO-331 (model-based development) and DO-333 (formal
  methods), which lets a proof stand in for some testing. **This change's
  central decision, that the core is generated and the generator is the
  thing to trust, is avionics' decision**, brought to safe Rust and to a
  model whose properties are proved rather than reviewed. The point was
  raised in this change's review on 2026-12-09, against an earlier draft
  that left guards and actions hand-written.
- **Statecharts generated as code.** SCADE's state machines (Safe State
  Machines) descend from Charles André's SyncCharts, which descend from
  David Harel's statecharts ("Statecharts: a visual formalism for complex
  systems", 1987). `ultrastate_graph` draws its charts in Miro Samek's
  Linear Statechart Notation (2026).
- **Back-to-back testing.** Model-based development in automotive
  (Simulink with Embedded Coder or TargetLink, under ISO 26262) runs the
  model and the generated code on the same inputs and compares them,
  in the loop of the model, of the software and of the processor. This
  change's replay of every explored step against the Lean semantics is that
  practice, made exhaustive within bounds.
- **Verified code generated from proved models.** HACL\* proves
  cryptography in F\* and extracts it to C through a small tool (KaRaMeL);
  the result ships in Firefox, the Linux kernel and Python. Verdi (Coq,
  2015) proves distributed protocols and extracts them; IronFleet (Dafny,
  2015) proves a replicated system against its protocol. CompCert proves a C
  compiler correct; seL4 proves a kernel down to its binary. Ferrocene is a
  Rust toolchain qualified under ISO 26262 and IEC 61508. This change sits
  among them: proofs as in Verdi and IronFleet, generation as in HACL\*, a
  qualifiable generator as in SCADE, a qualified compiler available as
  Ferrocene.
- **Bounded exhaustive exploration** of the real code, as stateright's actor
  models and longshore's explorer already do, here checking the generated
  code against the model's semantics step by step.

What is new is the combination: a statechart as the structure shared by
proof and code; domains bounded on both sides as the link between Lean's
numbers and Rust's; dispatch flattened and proved in Lean; and exhaustive
back-to-back testing as the evidence for every core while the generator's
own proof is still ahead.

## Goals / Non-Goals
- Goals: a core written once, in Lean, in a language whose semantics is a
  Lean function; its theorems proved over that semantics; every way a step
  could fail proved impossible before anything is generated; the whole core
  generated as safe Rust that allocates nothing and cannot panic; the
  dispatch flattened and proved; explicit bounds declared with the model and
  a generated exploration within them; every explored step replayed
  against the Lean semantics; a receipt for every core; traceability from
  the reference to the generated line; generated cores as fast as
  hand-written ones; a generator small enough to be qualified; an
  explorer of the workspace's own, `ultrastate_sweep`, that visits every
  state within the bounds and says so by count; and protocols, not only
  single cores, proved and explored as clusters of generated cores over a
  network model; and the big three of consensus, Paxos, Raft and
  Viewstamped Replication, each written from its paper and generated.
- Non-Goals: a core of a user's own, such as longshore's replica (to be rewritten on this change
  separately); proofs of liveness; the printer's proof, which is the next
  milestone, not this change; parsing bytes into typed messages, which stays
  at a core's hand-written, fuzzed edge; I/O, which stays in a hand-written
  driver under its contract; Mathlib; general Rust generation beyond `Core`.

## What is proved, what holds by construction, what is checked, what is trusted

| Claim                                                                                                                    | How it is held                                                                                                                                                             | Strength                                                                                                                                                                                                                                                                                                         |
|--------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| The core's theorems hold for every run                                                                                   | Lean proofs about `Core.eval` of the core (directly or through a denotation proved equal), checked by Lean's kernel; `#print axioms` lists only Lean's standard axioms     | Proved, no bound                                                                                                                                                                                                                                                                                                 |
| No step can fail: no overflow, no index out of bounds, no division by zero, no outbox overrun, every value in its domain | Proof obligations (G3), each proved before the emitter prints anything                                                                                                     | Proved, every input of every domain                                                                                                                                                                                                                                                                              |
| The flat dispatch is the chart's hierarchical semantics                                                                  | A theorem of the library, for every well-formed chart (G4)                                                                                                                 | Proved, once for all charts                                                                                                                                                                                                                                                                                      |
| The generated Rust means what `Core.eval` means                                                                          | The emitter prints `Core` syntax-directed (G5); every explored step is replayed against `Core.eval` (G8); every construct of the printer has its own tests                 | By construction, given the printer; checked back to back. The printer's proof is the next milestone                                                                                                                                                                                                              |
| The generated module has no path to a panic                                                                              | Every operation printed in a form that cannot panic, indexes proved in bounds (G3, G5); the release object checked for panicking symbols (G5, G13)                         | Proved for the source; checked for the binary that ships                                                                                                                                                                                                                                                         |
| The proofs use no axiom beyond Lean's standard three                                                                     | `#print axioms` of every theorem and obligation held to `propext`, `Classical.choice`, `Quot.sound` (G13); `sorryAx`, `native_decide`'s axioms and declared axioms refused | Checked on every build                                                                                                                                                                                                                                                                                           |
| The machine code means what the Rust means                                                                               | `rustc`, or a qualified toolchain such as Ferrocene                                                                                                                        | Trusted, or qualified                                                                                                                                                                                                                                                                                            |
| Every generated step within the declared bounds agrees with the model                                                    | Exhaustive exploration of the generated core, every event offered replayed (G7, G8)                                                                                        | Proved by exhaustion within the bounds, for the build that ran them: the binary the printer and the compiler produced was run, so neither is trusted there. It holds for a shipped build only as far as that build is the tested one (same compiler, flags and target); beyond the bounds, by construction alone |
| The explorer visits every state within the bounds                                                                        | `ultrastate_sweep`'s own tests; a deliberate bug in each model it explores found; its state counts equal to stateright's on the same models when ported (G14)              | Checked; the explorer judges, it does not ship                                                                                                                                                                                                                                                                   |
| A protocol's theorems hold for every run of the cluster                                                                  | Lean proofs over the cluster's step (G15): every node's step and every network fault, an inductive invariant over every reachable cluster                                  | Proved, no bound                                                                                                                                                                                                                                                                                                 |
| Every cluster step within the declared bounds agrees with the model                                                      | The cluster of generated cores and the generated network explored, every step replayed by the Lean cluster semantics (G15)                                                 | Proved by exhaustion within the bounds, as for one core                                                                                                                                                                                                                                                          |
| The edge (bytes to typed messages) and the driver (I/O)                                                                  | Hand-written: the edge fuzzed and property-tested, the driver explored under its contract                                                                                  | Checked; outside the generated core                                                                                                                                                                                                                                                                              |
| The Lean model represents its reference                                                                                  | A traceability table from the reference to the model, the reference's own correctness argument carried out in Lean, the reference's scenarios as Lean examples             | Reviewed; no tool proves it                                                                                                                                                                                                                                                                                      |
| Lean's kernel                                                                                                            | Small, and re-checkable by independent kernels                                                                                                                             | Trusted                                                                                                                                                                                                                                                                                                          |
| Lean's compiler, for the replay only                                                                                     | Runs `Core.eval` compiled; the definitions proved are the ones run                                                                                                         | Trusted; it judges, it does not ship                                                                                                                                                                                                                                                                             |

The conclusion this licenses: the theorems hold of every run of the model;
the generated Rust is the model's own code by construction, given the
printer; and every step within the declared bounds was shown by exhaustion
to agree with it, in the build that ran them, independently of the printer
and the compiler. So every run of the shipped core satisfies the theorems,
given the printer and the compiler; and within the bounds, for a shipped
build that is the tested one, independently of both. The back-to-back run
is therefore made with the release profile and target that ship.

## Decisions
- **Generation is the key, after avionics.** The core is generated, never
  hand-written; the generator is the one tool to trust, and so the one to
  make small, deterministic and qualifiable. Back-to-back testing is the
  evidence for each core while the printer's proof is ahead.
- **Lean is the source; nothing flows from Rust into what is proved.** No
  Lean definition is generated from Rust. The only data that flows from Rust
  to Lean is a trace, which the Lean semantics judges.
- **The core is a language embedded in Lean (`Core`), not ordinary Lean.**
  A generator needs the program as data with a semantics it can be held to.
  `Core` programs are Lean values with readable syntax (Lean macros);
  `Core.eval` is their meaning; proofs reason about `Core.eval`, or about an
  ordinary Lean function a tactic proves equal to it. Translating Lean's own
  elaborated terms to Rust was rejected: it puts a large, fragile translator
  in the trusted chain.
- **The dispatch is flattened in Lean and proved, not left to the macro.**
  The library computes, for each leaf and signal, the outcomes in order with
  their exits, actions and entries, and proves the table equal to the
  hierarchical semantics for every well-formed chart; the emitter prints a
  plain `match`. Then the macro is not in a generated core's trusted chain,
  and dispatch is faster (a flattened machine took 4.1 ns an event against
  7.4 ns declared, `bench/results/ultrastate_graph_dispatch.md`). The macro stays
  for machines declared in Rust.
- **Every domain is bounded below and above.** This is for algorithms and
  state machines, whose values have known ranges; a domain without both
  bounds has no Rust representation that matches it, and nothing unbounded
  is generated.
- **No failure path in a generated core.** Recursion and unbounded loops do
  not exist in `Core`; every operation that could fail in Rust carries a
  proof that it does not; the generated module forbids `unsafe`, allocates
  nothing, and has no `panic!`, `unwrap`, `expect` or `unreachable!`.
- **Every operation printed in a form that cannot panic.** Each `Core`
  operation is printed as a Rust form that cannot panic by its type or its
  definition, and whose result equals the operation's mathematical result
  whenever the operation's obligation (G3) holds. "No panic" is then a
  property of the printed text, checked by reading it, and does not depend
  on the optimizer or on the build profile. Indexing is the one exception,
  since safe Rust has no total form of it that keeps the element; each
  index is proved in bounds, and the shipped binary is checked to contain
  no panic path (G5).
- **Lean's three standard axioms, and no others.** A core's theorems and
  obligations may depend on `propext`, `Classical.choice` and `Quot.sound`,
  and on nothing else. Classical reasoning is allowed: the Rust is printed
  from `Core` programs, which are data, and proofs are erased, so a
  constructive proof would add nothing to the generated code's
  correctness. Where choice could reach what runs, Lean refuses it already:
  a definition that computes with it is `noncomputable`, and neither
  `lake exe emit` nor the replay can compile it; `decide` cannot evaluate a
  classical `Decidable` instance, so `Core.check` and `WellFormed` stay
  computable. What is refused is what would make a proof unsound or
  unfinished: `sorryAx` (an unfinished proof), `Lean.ofReduceBool` and
  `Lean.ofReduceNat` (from `native_decide`, which trusts the compiler in the
  kernel), and every `axiom` a model declares. A property a protocol rests
  on, such as two quorums intersecting, is proved, never assumed.
- **Explicit bounds are part of the model.** The bounds a core is explored
  within are declared in Lean beside it, generated into the exploration, and
  written on its receipt: "explored within its bounds" names the bounds.
- **The core's types are the model's types.** A generated core's state,
  events and outputs are generated from the same `Core` declarations the
  model uses, and so is the trace's codec: no hand-written abstraction
  stands between the Rust and the Lean of a generated core.
- **Hand-written code is the edge and the driver only.** Bytes become typed
  events at a hand-written, fuzzed edge; I/O happens in a hand-written driver
  under its contract; between them, everything is generated.
- **The library lives in `ultrastate_graph`**, as a Lake package in its
  directory (`UltrastateGraph`), left out of its Cargo package; the crate
  keeps no Cargo dependency, and a crate using a generated core needs no Lean
  to build or test.
- **The explorer is the workspace's own, `ultrastate_sweep`.** A port of
  stateright 0.31 (the fork `marvin-hansen/stateright`, which fixed its
  timeout and `is_done()`), named for what it does, so that it can diverge
  from stateright without the two being confused; `stateright` is taken on
  crates.io in any case. It keeps stateright's MIT license notice. It takes
  longshore's explorer's techniques, which scale where plain stateright did
  not: one walk over one world kept in an arena, going back by a copy put
  in place only where a decision has answers left, states merged by a
  digest, and explorations side by side, one to a core.
- **A protocol is proved and explored as a cluster.** A protocol's core is
  one node's step; its safety is a property of the nodes together over a
  network that loses, duplicates and reorders. So the network is a model in
  `Core` too, the cluster's step is defined in Lean from the nodes' and the
  network's, the protocol's theorems are proved over it, and the cluster of
  generated cores is explored and replayed against it.
- **The big three are the showcase, written from their papers.** Paxos,
  Raft and Viewstamped Replication are the staples of replicated systems,
  and each has a paper that states its protocol and argues its safety.
  Each is written in `Core` from its paper, not from a
  later restatement, so that the traceability table (G6) runs from the
  paper's sections to the generated lines. We found no published Lean
  proof of any of them that is about a generated program and uses Lean's
  core only, so the proofs are written here; mechanized proofs in other
  tools (Verdi's Raft in Coq, Paxos in TLAPS and Ivy) guide the choice of
  invariants and are no dependency.
- **A paper's unbounded numbers meet a domain's bound.** The papers' terms,
  ballots, views and logs are unbounded; a domain is not (G2). A step that
  would take a value past its domain's bound is an outcome of its own that
  changes nothing and emits nothing, so the obligation that every value
  stays in its domain (G3) is proved, safety is proved for every run, and
  only liveness ends at the bound. Each such outcome is a departure from the
  paper and is listed as one.
- **Exhaustive within bounds that fit a budget; a larger run is the
  second choice.** The theorems hold without bound, so exploration has one
  job: to show that the generated code agrees with the model, step by
  step. A step's agreement depends on the state before it, not on how deep
  that state lies, so most of the evidence comes from step agreement over
  generated states (G8), which is cheap and runs in parallel; the cluster
  exploration covers the order of steps and the faults between them, within
  small declared bounds. Each example's bounds are the largest that keep its
  default run, on every pull request, exhaustive within them and within its
  budget (G13), measured and recorded. The paper's scenarios that need more
  run as scripted runs. Only where coverage that matters still needs larger
  bounds does an example declare a `full` tier, run by
  `scripts/test-lean.sh --full` on a schedule; its receipt names the tier
  each line comes from.
- **No Mathlib.** Proofs use Lean's core (`omega`, `decide`, `simp`), so the
  Lean build stays within CI's budget on CI's machines; the toolchain is
  pinned.

## The contract

### G1 `Core`, the language
- **Types.** Domains (G2); `bool`; records of named fields; fixed arrays
  `[T; N]` whose length is a constant or a size parameter (G2); bounded
  sequences `Seq T N` (below); `Option T`; enumerations whose variants
  carry fields (events, messages, outputs); the outbox, a
  bounded sequence of outputs. Every type may appear in a field of a record,
  a variant or an array, so a message may carry a log.
- **Bounded sequences.** `Seq T N` holds between 0 and `N` values of `T`:
  a log, a ledger, the entries a message carries. Its operations are
  `len`; `get i` and `set i v`, each with `i < len` as its obligation;
  `last`, with `len > 0`; `push v`, with `len < N`; `take k` (Rust's
  `truncate`) and `drop k`, with `k ≤ len`; `append s`, with the sum
  of the lengths at most `N`; and assignment of a whole sequence. Its Lean
  meaning is `{ l : List T // l.length ≤ N }`. It is printed as a struct of
  an array `[T; N]` and a length of the domain `0 ≤ len ≤ N`, every slot at
  or past the length holding `T`'s declared default, so equality, hashing
  and the explorer's digest see only the values in use. The outbox is a
  `Seq` of outputs.
- **Expressions**, each with Rust's meaning: the arguments, constants and
  fields; `+`, `-`, `*`; `/` and `%` on unsigned domains (signed ones are
  left out until a core needs them); `&`, `|`, `^` (on a signed domain, on
  its two's complement), `<<`, `>>`;
  comparisons, of domains and, lexicographically by field order, of records
  whose fields are all domains (Raft's `(term, index)`, Viewstamped
  Replication's `(view, op)`, a ballot's `(number, priest)`); `min`, `max`;
  `if`; `match` on an enumeration or an `Option`, exhaustive; construction
  of records and variants; indexing an array by a value of a domain within
  its length; explicit widening casts and checked narrowing conversions.
  Each intermediate value has its operands' representation, which must
  agree.
- **Statements**: `let`, and `let mut` for a local that later statements
  of the same function assign; assignment to a local, to a field of the
  state, or to an element of an array or a sequence in it; `for` over the
  values of a domain, the only loop, whose body may assign to locals
  declared before it, which is how a function counts a quorum or finds the
  largest of the replies it holds; `emit` of an output into the outbox;
  calls to other functions of the core. A `for` over a domain is printed as
  iteration over the domain's generated constant array of its values, so
  no value is constructed and nothing is unwrapped.
- **Functions**: parameters and results of `Core` types; a guard reads the
  state and the event; an action may also assign to the state and emit. The
  call graph is acyclic: no recursion.
- **Durable and ghost fields.** A field of a record may be declared
  `durable`, kept across a crash (G15), or `ghost`, kept for proofs only,
  with a type of `Core`. A ghost update, a block of statements of its own,
  is the only place a ghost field is read or assigned; it assigns only
  ghost fields and its own locals, emits nothing, and calls no action,
  which `Core.check` enforces. A record with a ghost field is built only in
  a ghost update, and its relation names no ghost field; a whole record may
  be copied outside one, its ghost fields with it, which erasure drops from
  both sides. `core!` writes `durable x : T`, `ghost x : T` and
  `ghost { … }`. Ghost fields are
  never generated, never written by the codec, and left out of the
  replay's comparison and the explorer's digest. The library proves once,
  for every program that checks (`eval_erase`), that the program without
  its ghost updates, run on the inputs with their ghost fields erased,
  gives the outcome with its ghost fields erased, or the same fault; a run
  that faults inside a ghost update is the one exception, since the erased
  program never runs it. A history of the cluster, such as every message
  ever sent, is kept in the Lean cluster state (G15), not in a core.
- **Semantics**: `Core.eval`, a total Lean function, gives every program its
  meaning; `Core.check`, decidable, types it. A program that does not check
  is refused before anything else.

### G2 Domains, size parameters and records

- **A size parameter** is a constant of a core with an outer domain of its
  own (a cluster's size `n` with `1 ≤ n ≤ 7` and `n % 2 = 1`). Array
  lengths, sequence capacities and domains (a node's index below `n`) may
  depend on it. A core's theorems and obligations are proved for every
  value of its outer domain. The emitter prints one module for each value
  an example instantiates, since a Rust array length computed from a const
  generic is not stable Rust; each instantiation is explored and replayed
  on its own.
- **A domain** is a set of integers with a lower bound, an upper bound and a
  predicate in a small predicate language (comparisons between its
  variables and with constants, `%` by a constant, `&&`, `||`, `!`), whose
  Lean type is `{ x : Int // lo ≤ x ∧ x ≤ hi ∧ p.eval x = true }`. Its bounds
  choose the narrowest Rust integer type that holds them; a domain without
  both bounds, or that no Rust type holds, is refused. It is generated as a
  newtype with a private field and one constructor returning `None` outside
  the domain, `get`, `MIN`, `MAX`, and the usual derives.
- **A domain bounded by a value known only at run time** (a replica's
  index below its current configuration's size) is not in this change. It
  comes with reconfiguration, which changes a configuration while the core
  runs; that change brings it as a token minted by its owner. Here every
  bound is a constant or a size parameter, fixed for each instance.
- **A record** whose fields are related (`durable ≤ committed ≤ prepared`)
  carries the relation as a predicate over its fields; its constructor
  checks it, and every `Core` function that assigns to it proves it kept:
  a local record after each assignment inside it, the state at the end of
  every action, one another action calls among them.
- **Checked against its meaning**: each generated constructor against the
  predicate's `eval`, over every value of a representation of up to 16 bits,
  and above that over the edges (the bounds, their neighbours, the
  representation's limits, the predicate's constants and their neighbours)
  and 10,000 values drawn from a recorded seed.

### G3 Obligations discharged before generation
For every function of a core, over every input of its domains and every
state its record's predicate admits, Lean must prove before the emitter
prints it:
1. every intermediate value lies within the representation printed for it;
2. every index lies within its array's length;
3. every divisor and every modulus is not zero;
4. every shift is narrower than its operand;
5. every value assigned to a domain or a record lies in it;
6. every `push`, `append`, `take`, `drop`, `get`, `set` and
   `last` of a sequence keeps within its length and its capacity, and the
   outputs one step can emit fit the outbox's capacity;
7. every `match` is exhaustive (by `Core.check`).

A core whose obligations are not all proved is not generated, and the
emitter names the obligation and the function. Termination needs no
obligation: `Core` has no recursion, and its loops run over bounded
domains. The obligations are the conditions `core_vc` leaves when it runs
a function under the postcondition `True`: each operation's condition is a
goal of its own, at the statement it belongs to.

`core_obligation` proves a function obliged: it takes the inputs apart
into their fields, each with its domain's bounds (a sequence by its
length, an enumeration by its variant, the event only if the function
reads it), and runs `core_vc` under the postcondition `True`. A refusal
names the obligation, the function, and the condition that fails, such as
`5 ≤ hi` for an action that raises `lo` alone under `lo ≤ hi`. A function
called inside an expression is evaluated in place, every case of its
inputs with it; a rule that takes the callee's value from its own proved
obligation, so that a quorum check costs one case, is the next step, as
the protocols' cores call their reads functions in conditions.

The emitter's registry of test cores prints programs whose obligations
fail on purpose, to check the printers where `Core.eval` faults; a core
that ships is registered with the proofs of `Prog.Obligations` and
`Machine.Obliged`, so one without them is not generated.

A machine adds one obligation of its own (`Machine.Obliged`): from every
configuration its chart can be in, every state its record admits and
every event, `start` and a step end without a fault. A step runs several
actions on one outbox, its exits', its transition's and its entries', so
the outputs of a whole step must fit the outbox, which the obligations of
its functions, each run alone, do not give.

Each obligation is what makes its operation's printed form (G5) exact:
obligation 1 makes a wrapping operation equal to the mathematical one,
obligation 3 lets a divisor be printed as a non-zero type, obligation 4
makes a masked shift equal to the plain one, and obligation 2 makes an
index's bounds check never fail.

### G4 Charts, and their dispatch flattened

A chart in Lean has every construct of the notation (S0): states and
their parents, entry and exit actions, initial transitions with actions,
shallow and deep history, transitions with one or more triggers, targets
entered directly or through history, internal transitions, `pass`, nested
choices after an optional action; `chart! { … }` writes it in S0's
grammar. A machine is a `Core` program and its chart: the chart's signals
are the variants of the program's event, its guards are functions of the
program that only read and give a `bool`, its actions are actions of the
program, none taking arguments; an entry, exit or initial action reads no
event, itself or through a call, since none is in hand at the start.
`WellFormed` is the notation's rules (S3) as a decidable predicate, each
refusal worded as Rust's `checked()` words it, and one more: every name is
an identifier of ASCII letters, digits and `_`.

The library gives the notation's semantics (S1) as a function, `dispatch`,
over any guards and actions, and `flatten`, which computes for each leaf
and signal a tree of what one event does: the actions before choices, the
guards in order, and the outcomes, each with its exits, its action and its
entries, each with its action, and how its target lands: at a leaf known
from the chart, or, through history, at a leaf chosen by what the target
remembers, one case for each thing it can remember, each with what the
states with history above that leaf come to remember. Run in order without
the chart, the tree does what `dispatch` does: a theorem of the library (`flatten_dispatch`), for every chart,
configuration and state, well
formed or not. A remembered state a history cannot hold, which no run
writes, counts as nothing remembered, so that the tree's cases are the
states it can hold. The emitter prints the tree as a `match` on leaf and
signal. Labels (`state.TRIGGER[guard]…`, as `GRAPH.label` prints them)
identify the chart's outcomes: a well-formed chart prints none twice (`labels_printed_unique`), and every outcome
`dispatch` reports is one of
them (`dispatch_mem`). The semantics reproduces QP's log
of `qhsmtst` and the crate's test runs of the lamp, the toaster and the
machine of every kind.

### G5 The whole core generated as safe Rust
`lake exe emit <core>` prints one Rust module for a core: its domains,
records and enumerations; its functions; its state type with the
flat dispatch as a `match` on leaf and signal; its `GRAPH` (for drawing and
coverage, through `ultrastate_graph`'s runtime types) and coverage
marks; its trace codec (G8); and its exploration (G7). The module:

- forbids `unsafe` (`#![forbid(unsafe_code)]`), allocates nothing, and
  contains no `panic!`, `unwrap`, `expect`, `unreachable!` or indexing
  that G3 has not proved in bounds;
- prints each operation in a form that cannot panic:

  | `Core`                 | Rust                                                                                                                                                                                | Exact when                                    |
  |------------------------|-------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|-----------------------------------------------|
  | `+`, `-`, `*`          | `wrapping_add`, `wrapping_sub`, `wrapping_mul`                                                                                                                                      | the result fits its representation (G3.1)     |
  | `/`, `%`               | the dividend divided by a `NonZeroU8`…`NonZeroU64` divisor, through the standard `Div` and `Rem` impls that cannot panic; unsigned domains only                                     | the divisor's domain excludes 0 (G3.3)        |
  | `<<`, `>>`             | `wrapping_shl`, `wrapping_shr`                                                                                                                                                      | the shift is narrower than its operand (G3.4) |
  | `a[i]`                 | a constant index as `a[k]`, which the compiler checks; any other as `a.get(i)` read with the type's default for `None`, and written through `a.get_mut(i)`, a `None` left unwritten | `i` lies within `a`'s length (G3.2)           |
  | a narrowing conversion | `TryFrom`, its `Err` arm the domain's outcome for a value out of range                                                                                                              | always (no obligation)                        |
  | a `Seq` operation      | the array slot at the length, the length a domain; `get`, `set` and `last` index as `a[i]` does                                                                                     | the operation's obligation holds (G3.6)       |
  | `for` over a domain    | `for v in Domain::VALUES`, a generated constant array                                                                                                                               | always (no obligation)                        |

  The wrapping forms mean the same in the development and release
  profiles; plain `+` panics in one and wraps in the other, and so differs
  between them exactly where an obligation would be false. Signed `/` and
  `%` are left out of `Core` until a core needs them;
- holds, in its compiled object, no path to a panic: `scripts/test-lean.sh`
  builds every registered core and machine with the release profile that
  ships (`opt-level = 3`, one codegen unit, `panic = "abort"`), every item
  compiled (`-C link-dead-code`), and fails if the object refers to
  `core::panicking`, `panic_bounds_check` or a `*_fail` helper, naming the
  functions that do; a deliberate fixture, an array indexed by a plain
  integer, must be refused. Fat LTO applies to a binary, not to a library's
  object, whose items it would drop. `Ord` is not derived, as its `clamp`
  can panic; `PartialOrd` gives `Core`'s order. The claim of the source is
  proved (G3); the claim of the object is checked;
- is the same bytes on every host for the same core;
- names, on every generated item, the `Core` definition it came from and the
  reference section that definition carries (`@[ref "VR Revisited §4.2"]`);
- passes `cargo clippy -- -D warnings` under the workspace's lints;
- is committed, held to the emitter's output by `scripts/test-lean.sh` on
  every pull request, and rewritten with `ULTRASTATE_REDRAW=1`.

A crate using a generated core builds and runs its ordinary tests without
Lean. The generated core is driven by a hand-written driver through the
core's events and outputs only.

### G6 Traceability
Each `Core` definition may carry the section of its reference it
implements. The emitter writes, beside the module, the table from each
reference section to its `Core` definitions and their generated items, and
from each theorem to the reference's claim it proves, so a reviewer can
read the chain from the reference to a line of Rust in both directions.

### G7 Explicit bounds, and the exploration generated
A core declares, in Lean beside its model, the bounds it is explored
within: its initial states, the values of its size parameters, and for each
field of its events a finite range inside its domain. Every choice the
model leaves to a node or to its environment arrives as a field of an
event, since a `Core` function is deterministic: the ballot a priest
starts, the quorum he picks, the decree he proposes, the moment a timer
fires, the value a client submits. The explorer offers every value the
bounds allow, and a guard refuses an event whose choice the protocol
does not permit (a ballot not above `lastTried`), which both semantics
show as a step that handles nothing. The emitter generates an `ultrastate_sweep` model of
the generated core over those bounds, offering every event the bounds allow
from every state, with the core's invariants (written as `Core` predicates,
and proved in Lean) as `always` properties, and the scenarios it must
reach as `sometimes` ones. The bounds are written on the core's receipt.

### G8 Back-to-back testing
Every step the generated exploration takes, and every step of a stress
simulator where the core has one, is written to a trace by the generated
codec: the leaf and state before, the event, the outcome's label, the
outputs, the leaf and state after. The compiled Lean semantics replays
every line and must reach the same label, state and outputs, or handle
nothing where Rust handled nothing. A run fails unless it replayed as many
steps as its states offered events, and unless every outcome of the chart
was taken. Lines carry their whole state before, so they are
independent: deduplicated, sharded, replayed in any order.

Two runs give the evidence, at different costs:

- **Step agreement.** The Rust and the Lean step must agree from every
  state the core's record predicates admit, reachable or not, since G3's
  obligations are proved over those states too. For each core, every
  admitted state and every event within the declared domains are generated
  and offered one step each: exhaustively while their number fits the
  budget, and above that over the domains' edges and values drawn from a
  recorded seed, as G2 checks constructors. It needs no frontier and no
  memory of visited states, and runs in parallel.
- **Cluster exploration.** The reachable clusters within the declared
  bounds, explored exhaustively (G14, G15): the steps the protocol takes
  in order, the network's faults between them, and the outcomes and
  scenarios the step-agreement run cannot aim at.

The paper's own scenarios (Raft's Figure 7 and 8, a Synod ballot that
fails for want of a quorum) are scripted runs: a list of the chooser's
answers (G14) replayed as an ordinary test, at whatever size and depth the
scenario needs, without exploring around it. For a generated core this checks the printer and the compiler
together, step by step, against the semantics the theorems are about. The
run is made with the release profile and the target that ship, so the
binary checked is the binary shipped.

### G9 A receipt for every core
The emitter and the replay write a receipt beside the generated module: the
core and its reference; every theorem and the axioms it depends on, which
are Lean's three standard axioms at most; the
obligations proved; the generator's version and the Lean toolchain; the
bounds explored, the states, the steps offered and replayed, the outcomes
covered, the mismatches (none, or the run fails); the Rust toolchain. It is
the evidence a reviewer, an auditor or a customer reads, and it states what
is proved, what holds by construction and what was explored, in the words
of this design's table.

### G10 Generated cores as fast as hand-written ones
A generated core's step is measured against the same core written by hand
in the same shape (the spike's machine first), and must be no slower at the
median of five runs; dispatch is a flat `match`, integers are plain
operators the obligations make exact, and nothing is allocated.

### G11 Machines declared in Rust
`statechart!` keeps working for machines declared in Rust. Its dispatch is
held to the Lean semantics: the crate's test machines that together use
every construct are written in `Core` and their declarations emitted for the
macro; random walks of each, with a recording context answering guards at
random and logging guards asked and actions run, are replayed by the Lean
semantics, which must ask the same guards in the same order, run the same
actions, give the same labels and reach the same configuration (leaf and
history memory, which the machine gives read-only). A machine declared in
Rust may be replayed against a Lean model as G8 does, through an
abstraction its application writes and a deliberate bug for every abstract
field; such a machine's code is hand-written, and its receipt says so.

### G12 Counting at scale
Coverage counters are kept in shards, one a thread up to a fixed number,
each on cache lines of its own, summed when read and cleared when reset;
no allocation, exact counts. Under `--cfg ultrastate_explore` nothing is
counted. Measured on 2026-12-09 (M3 Max, release): a dispatch with one
shared table, 317 ns at eight threads; with counting off, 0.93 ns; the
counters alone, one shared table 215 ns a count at eight threads, a shard a
thread 1.2 ns.

### G13 CI
`scripts/test-lean.sh`, on every pull request beside the explorations:
`lake build` (the library's theorems, every core's theorems and
obligations, `emit` and `replay` compiled); the axioms of every theorem and
every obligation, as `#print axioms` lists them, held to `propext`,
`Classical.choice` and `Quot.sound`, any other failing the run and named;
every generated module held to the emitter; every generated core's release
object checked for a path to a panic (G5); the printers' checks (G2) and their per-construct tests, the
walks of G11, and every core's back-to-back run with its receipt. The
library's own part stays within three minutes on CI. A core states its own
budget; each of the three examples, every size it instantiates and both
runs of G8 together, stays within ten minutes on a GitHub-hosted runner, the three in parallel
jobs. `scripts/test-lean.sh --full` runs the `full` tiers on a schedule,
within the six hours a hosted job may take; a pull request never waits for
it.

### G14 The explorer, `ultrastate_sweep`
A crate of the workspace, ported from stateright 0.31 as the fork
`marvin-hansen/stateright` has it, with stateright's MIT license notice
kept beside the workspace's own (the ported files name both), and free to
diverge from it; no compatibility with stateright's API is promised. Every
exploration a core generates (G7) and every cluster exploration (G15) runs
on it; stateright is no dependency of the workspace.

- **Exhaustive by construction.** A run ends when no state is left
  unvisited within its bounds, or fails naming the bound that ended it
  (states, steps, time); it never stops because each `sometimes` property
  has an example, the stateright behaviour that once ended a run after
  2,071 of 136,124 steps. It reports the states visited, the events offered
  and the steps taken, so "every step was replayed" is a count compared.
- **Bounds stated.** Bounds on faults, on departures from the first order
  of events, and on depth are arguments of the run and lines of the
  receipt.
- **Scales as longshore's explorer does.** One thread walks the tree
  depth-first over one world kept in an arena, going back by putting a copy
  of the world in place, copied only where a decision has answers left;
  states are merged by a digest that leaves out what only records history,
  and each first merge is audited (the state replayed and compared whole);
  the explorations of a binary run side by side, one to a core. Every
  random decision is asked of a chooser, seeded or scripted, so a failing
  list of answers replays as an ordinary test.
- **Symmetry.** Where a model declares nodes interchangeable, and Lean
  proves its step commutes with renaming them (G15), states equal up to a
  renaming of nodes are merged.
- **Measured.** On the spike's machine and on Paxos's Synod protocol, against
  stateright 0.31 on the same model: the same states counted, and no
  slower at the median of five runs; recorded in `bench/results/`.

### G15 Protocols across nodes
A protocol's theorems are about clusters, so a cluster is defined in Lean:

- **The network**, a `Core` model with bounded domains: messages in flight
  as a bounded multiset; delivery in any order; loss, duplication and delay;
  partitions; a node's crash and its restart. A message sent while the
  network holds its bound of messages is lost: every protocol here
  tolerates loss, so the bound costs liveness and no safety, and the
  obligation that a send fits is proved.
- **Crash and restart.** A crash keeps the fields declared `durable` (G1)
  and nothing else. The restart sets every other field to the initial
  value the core declares and enters the chart's declared restart state (Raft's follower, Viewstamped Replication's
  recovering replica); its
  obligations are those of any step, so the record relations hold after it.
  The generated core exposes its durable fields as one value, which is what
  a driver must persist before it acknowledges a step.
- **The cluster's step**: one node's step on one delivered message or one
  timer, its outputs put in flight; or one network fault. Defined from the
  nodes' generated cores and the network, so the cluster is what runs.
- **History.** The cluster's state may carry ghost fields (G1) that the
  theorems need and the papers reason with: every ballot cast (Paxos's
  𝓑), every message ever sent, the leader elected in each term. The
  cluster step updates them; nothing generated holds them.
- **The protocol's theorems** proved over every cluster the step can reach,
  as an inductive invariant (the spike's `committed_held_by_two` over
  `Reach`, made a theorem of the cluster). Where nodes are interchangeable,
  the theorem that the cluster's step commutes with renaming them, which
  licenses G14's symmetry merging.
- **Bounds** declared in Lean beside the cluster: the number of nodes, the
  messages in flight, the faults of each kind, crashes, the largest view or
  term, the length of a log, the depth.
- **Explored and replayed.** The generated cores and the generated network,
  composed as the Lean step composes them, explored by `ultrastate_sweep`
  within the bounds; every cluster step written by the generated codec and
  replayed by the Lean cluster semantics, as G8 does for one core.
- **The first protocol**: Paxos's Synod protocol among three priests (G16).
- **Not here**: liveness, and the network of a real deployment, which stays
  in a hand-written driver under its contract.

### G16 The big three, from their papers

Each protocol is written, proved, generated and checked by one method:

1. **Read.** The paper's sections in scope become the rows of a
   traceability table (G6): each section, the `Core` definitions that
   implement it, their generated items, and the theorems that prove its
   claims. The paper's own scenarios become Lean examples.
2. **Depart in the open.** Every place the model differs from the paper is
   listed with its reason: a bound where the paper has none, a message
   merged or split, a choice the paper leaves open. A departure not listed
   is a defect of the model.
3. **Prove the paper's claims** over every reachable cluster (G15), in the
   paper's words where it states them.
4. **Generate, explore and replay** the cluster as G7, G8 and G15 do, with
   a deliberate bug of the paper's own kind caught.

| Protocol                | Paper, in scope                                                                                                        | Claims proved                                                                                                                                                                | Durable across a crash                                                    |
|-------------------------|------------------------------------------------------------------------------------------------------------------------|------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|---------------------------------------------------------------------------|
| Paxos                   | *The Part-Time Parliament* (Lamport, 1998): §2 and its appendix, the Synod protocol; §3, the multi-decree Parliament   | B1–B3 (§2.1) inductive; the Synod's consistency, no two different decrees chosen (appendix); the Parliament's, no two ledgers with different decrees under one number (§1.2) | Each priest's ledger, as the paper keeps it                               |
| Raft                    | *In Search of an Understandable Consensus Algorithm*, extended version (Ongaro and Ousterhout, 2014): §5, its Figure 2 | Figure 3: Election Safety, Leader Append-Only, Log Matching, Leader Completeness, State Machine Safety                                                                       | `currentTerm`, `votedFor` and the log, as Figure 2 declares               |
| Viewstamped Replication | *Viewstamped Replication Revisited* (Liskov and Cowling, 2012): §4, normal operation, view changes, recovery           | §8.1: every committed operation survives into every later view at the same position; §8.2: recovery keeps it                                                                 | Nothing, as §4.3 assumes; recovery restores state from the other replicas |

Two departures are known before any model is written. A paper's
unbounded numbers are bounded (Decisions). And Viewstamped Replication's
recovery nonce (§4.3) is fresh by assumption, which no bounded domain can
give: the restart event carries the nonce, and the explorer offers only
nonces no message in flight holds, which is the paper's assumption made
explicit. Raft's state machine and Viewstamped Replication's service are
outside the core: applying an entry, or making the up-call, is an output,
and State Machine Safety is stated over those outputs.

Out of scope: membership changes and reconfiguration (Raft §6, Revisited
§7), log compaction and state transfer (Raft §7, Revisited §5),
Revisited's optimizations (§6), and liveness. They are left out, not
departed from: a model of a section in scope does not depend on them.

Each protocol is an example of its own, `examples/<protocol>/`, laid out
the same way so that each can be followed from the publication to the
Rust:

- `paper/`: the publication, the sections in scope, the claims to prove,
  the state kept across a crash, the deliberate bug, and the list of
  departures (steps 1 and 2);
- `proof/`: a Lake package depending on `UltrastateGraph` alone, which
  holds the model in `Core`, its cluster, its theorems, its obligations
  and its bounds (step 3);
- `code/`: the workspace crate `ultrastate_example_<protocol>`, written by
  the emitter, with its traceability table, its receipt and its
  exploration, built and tested without Lean (step 4). Paxos comes first, since the Synod is
  the smallest of the three and is G15's first cluster; Viewstamped
  Replication and Raft follow on the network and cluster it proves out.

## How to choose a domain: a guide
- **Name both bounds.** A count of replicas is `1 ≤ n ≤ 7` with
  `n % 2 = 1`, not "a natural number"; an op number is bounded by what the
  log can hold in its lifetime, not by `u64::MAX` for want of thought.
- **Make the domain the precondition.** A function that needs `n ≠ 0` takes
  a domain without 0, and its obligation is discharged by the domain.
- **A bound that is another value's**: a size parameter, when the value
  is fixed for an instance; one that changes at run time waits for
  reconfiguration's tokens.
- **Values in a relation**: a record carrying the relation.
- **A result that may leave its domain**: `Option` in the type, the theorem
  saying when it is `some`; a conversion is `From` only where Lean proves the
  source within the target, `TryFrom` otherwise.
- **Something `Core` cannot express** (parsing bytes, I/O): the edge or the
  driver, hand-written, its inputs and outputs still domains.

## Qualification readiness
Nothing here is certified, and this change claims no certification. It is
built so that qualification, where a user needs it, has its evidence:

- **A small generator** printing a small language syntax-directed, each
  construct with its own tests; the printer is the one part whose
  correctness is not proved.
- **A documented semantics of its input**, `Core.eval`, which is the
  semantics the proofs use.
- **Deterministic output and traceability** from reference to generated
  line (G5, G6), as DO-331's model-based development expects.
- **Back-to-back evidence for every core** (G8), as model-based development
  practices it, exhaustive within declared bounds.
- **The next milestone**: a Lean semantics of the Rust subset the emitter
  prints, and a proof that the printer preserves `Core.eval` into it. With
  that and a qualified compiler (Ferrocene), the chain from a proved model
  to machine code has no unproved link but the compiler's qualification and
  the model's faithfulness to its reference.

## Alternatives considered
| Option | What it offers | Why not here |
|---|---|---|
| Hand-written Rust checked against a Lean model (this change's earlier draft and the spike) | Simple; every step within bounds proved by exhaustion | Hand-written code is what generation removes; its link beyond the bounds is evidence only |
| SCADE (KCG) and Simulink with Embedded Coder | Qualified generation, decades in service | Proprietary; generate C; models are reviewed and model-checked, not proved in a proof assistant; the precedent this change follows, not a tool it can use |
| Google's Anneal (Lean over captured MIR) | Proofs about compiled Rust | Rejected 2026-12-09: x86-64 Linux only, Rosetta refused, no dependencies, closures, function pointers or statics, proofs over bytes |
| Aeneas and Charon (Rust translated to Lean) | Proofs about the Rust as written | Authority runs from the code to the proof; a compiler driver pinned to a nightly; heavier proofs |
| Verus or Creusot (proofs in Rust) | Proofs of the Rust as written, by an SMT solver | Hand-written code remains, with annotations; a reference's proof written again for a solver |
| F\* with KaRaMeL, as HACL\* does | Proved code extracted to C, in service | Targets C; a different proof language and toolchain |
| Coq extraction, as Verdi does | Proved protocols extracted | Targets OCaml, with a garbage collector and allocation, against the cores' requirement of no allocation after setup |
| Translating Lean's elaborated terms to Rust | No embedded language to learn | A large, fragile translator in the trusted chain |
| stateright as a dependency (the fork, a git dependency) | No port to keep | It stops early unless an `always` property exists; it does not scale as longshore's explorer does; a git dependency keeps the crates using it unpublished; and the fork's changes would drift from upstream under upstream's name |
| longshore's explorer moved as it is | Proven at scale on longshore's simulator | Written for longshore's `World` and simulator; its techniques are taken into the port instead |
| One core explored alone, its protocol argued by hand | Smaller explorations | A protocol's safety is a property of the cluster; argued by hand, it is the part left unproved |

## Risks / Trade-offs
- Writing a core in an embedded language is less fluent than writing Rust
  or plain Lean → Lean macros give it a readable syntax; the spike's machine
  and the test machines are the first worked examples.
- Proofs about `Core.eval` are heavier than about plain functions → a
  program logic, one rule for each form of statement proved once from
  `Core.eval`'s definitions, and `core_vc`, which applies the rules one
  statement at a time and simplifies only what the next rule needs; a
  function is proved equal to a plain Lean function that way, and the
  protocol proofs use that. Measured (M3 Max): a vote by a node known only
  by its domain, 8 s; a loop over three symbolic votes (eight cases) and
  the quorum's output for any two voters, 20 s together. Unfolding the
  whole of `Core.eval` at once did not finish the vote in 78 s.
- Obligations add work to every function → most are discharged by `omega`
  from the domains' bounds; one that is hard is a sign a domain is too wide.
- The language may lack a construct a core needs → it grows by one construct
  at a time, each with its semantics, its printing, its tests and its
  obligations; what cannot be expressed stays at the edge or in the driver.
- Generated code must be as fast as hand-written (G10) → it is measured
  first, on the spike's machine.
- Lean's releases change → the toolchain is pinned and moved deliberately.
- A ported explorer is code to maintain, and drifts from stateright → it is
  named apart so that drift confuses no one, and held by its own tests, its
  deliberate bugs, and the count of states against stateright when ported.
- A cluster's states grow fast with nodes, messages and logs carried in
  messages → bounds are small and declared, raised only as far as the
  budget measures; step agreement over generated states carries most of
  the evidence and needs no exploration; symmetry merges renamed states,
  licensed by a theorem; the paper's deep scenarios are scripted runs; a
  `full` tier on a schedule is the last resort.
- Proving the big three is a large piece of work: Verdi's proof of Raft in
  Coq took about 50,000 lines → the order is Synod, Parliament, then the
  other two on the cluster the Synod proves out; invariants are taken from
  the published mechanized proofs; `core_vc` keeps the proofs about plain
  Lean functions; each paper's scope leaves out
  reconfiguration and compaction.
- `decide` on a large chart can be slow in the kernel → the flattening is
  proved once for all charts, not per chart; no `native_decide`.

## Migration Plan
Nothing migrates. Machines declared in Rust are unchanged. The first
generated core is the spike's machine, moved onto the library; the first
protocol is Paxos's Synod, then the Parliament, Viewstamped Replication and
Raft. A core of longshore's follows on its own change, in the longshore
repository.

## Open Questions

- Settled on 2026-12-10: `Classical.choice` is allowed in a core's theorems
  and obligations; Lean's three standard axioms are allowed and every other
  is refused (Decisions). The spike's `committed_held_by_two` depends on
  choice and stays as it is.
- Settled on 2026-12-10: the library, the generator and this change live
  in the repository `ultrastate`, moved from longshore, which uses it as a
  dependency; every crate is named `ultrastate_<part>`, with underscores
  (`ultrastate_graph`, formerly `stategraph`; `ultrastate_sweep`, the
  explorer; `ultrastate_bench`).

## Evaluation against the Miniature Guide to Critical Thinking
Read against the guide's elements of thought and intellectual standards
(Paul and Elder, `ctx/MiniatureGuideCriticalThinking.pdf`). The first three
passes reviewed the earlier draft, in which guards and actions were
hand-written and checked; their findings that still apply are kept, with
where this design meets them. The fourth pass reviewed this design.

| Pass | Element or standard     | Finding                                                                                                                                                                                                                                            | Where it is met                                                                                                                                                                  |
|------|-------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
| 1    | Purpose, clarity        | "Verified end to end" claimed more than the link gave                                                                                                                                                                                              | *What is proved…*: each claim with its strength; the conclusion stated with its conditions                                                                                       |
| 1    | Question at issue       | One question was three: structure, semantics, data                                                                                                                                                                                                 | G4 (structure and semantics proved), G5 (generated), G8 (checked back to back)                                                                                                   |
| 1    | Information             | The spike's numbers come from a flat chart of two states                                                                                                                                                                                           | Context names their scope; G10 and Risks measure first                                                                                                                           |
| 1    | Assumptions             | The replay runs compiled Lean, not the kernel                                                                                                                                                                                                      | The table: Lean's compiler judges, it does not ship                                                                                                                              |
| 1    | Implications, depth     | Comparing states alone passes a core that sends the wrong message                                                                                                                                                                                  | G8: outputs compared                                                                                                                                                             |
| 1    | Logic, accuracy         | An exploration that stopped early passed                                                                                                                                                                                                           | G8: exhaustive by count; G7: an `always` property in every generated exploration                                                                                                 |
| 1    | Breadth                 | Bounded steps miss deep states                                                                                                                                                                                                                     | G8: stress runs and states generated at domains' edges                                                                                                                           |
| 1    | Point of view           | Users of the crate who do not use Lean                                                                                                                                                                                                             | G5: no Lean to build or test; G11: Rust-declared machines unchanged                                                                                                              |
| 2    | Logic                   | The replay failed one way only                                                                                                                                                                                                                     | G8: the same label, state and outputs, or nothing handled on both sides                                                                                                          |
| 2    | Implications            | Changing a core needs Lean; the Lean package would ship in a published crate                                                                                                                                                                       | Decisions: left out of the Cargo package; G5: building needs no Lean                                                                                                             |
| 3    | Accuracy, fairness      | "Checked, not proved" undersold an exhaustive exploration                                                                                                                                                                                          | The table and the conclusion: proved by exhaustion within the bounds                                                                                                             |
| 3    | Concepts                | A domain without an upper bound has no matching Rust type                                                                                                                                                                                          | Decisions and G2: both bounds, always                                                                                                                                            |
| 3    | Accuracy                | Lean's integer division need not be Rust's                                                                                                                                                                                                         | G1: Rust's meaning for every operator                                                                                                                                            |
| 4    | Purpose                 | The earlier draft's purpose was checking hand-written code; the owner's intent is generation                                                                                                                                                       | Context states the intent; Decisions: generation is the key; Non-Goals exclude hand-written cores                                                                                |
| 4    | Assumptions             | Generation moves trust to the printer, unstated in the earlier draft                                                                                                                                                                               | The table: the printer, by construction and checked back to back; *Qualification readiness*: its proof the next milestone                                                        |
| 4    | Assumptions             | The macro's dispatch would sit in every generated core's trusted chain                                                                                                                                                                             | Decisions and G4: dispatch flattened in Lean and proved for every chart; the macro only for Rust-declared machines                                                               |
| 4    | Depth                   | A generated step could still fail in Rust (overflow, index, division, outbox)                                                                                                                                                                      | G3: each a proof obligation before generation; G5: no failure path                                                                                                               |
| 4    | Concepts, precision     | "Explored within its bounds" did not say where the bounds are written                                                                                                                                                                              | G7: declared in Lean, generated, on the receipt                                                                                                                                  |
| 4    | Implications            | An application's abstraction stood between Rust and Lean, trusted                                                                                                                                                                                  | Decisions: a generated core's types and codec are the model's; the abstraction only for Rust-declared machines (G11)                                                             |
| 4    | Relevance, significance | Without a stated end, "qualifiable" is a slogan                                                                                                                                                                                                    | *Qualification readiness*: what exists, and the printer's proof as the next milestone                                                                                            |
| 4    | Fairness                | The idea's origin was not attributed                                                                                                                                                                                                               | *Where the idea comes from*                                                                                                                                                      |
| 4    | Breadth                 | What `Core` cannot express was left implicit                                                                                                                                                                                                       | Decisions: the edge and the driver; the guide's last item                                                                                                                        |
| 4    | Clarity                 | Four names (chart, machine, core, model) used loosely                                                                                                                                                                                              | Context and G1: a *core* is generated from a *model* in `Core`; its *chart* is its structure; a *machine* is a Rust-declared chart                                               |
| 4    | Logic, accuracy         | The back-to-back row claimed the agreement within bounds "given the printer and the compiler"; the replay runs the binary they produced, so within the bounds it needs neither, but holds for a shipped build only if that build is the tested one | The table and the conclusion corrected; G8 run with the release profile and target that ship                                                                                     |
| 4    | Accuracy, fairness      | The proposal said nothing comparable is in common use, a claim of absence no one can check                                                                                                                                                         | The proposal: nothing comparable *known to us*                                                                                                                                   |
| 5    | Breadth                 | "Algorithm or protocol" was promised, but only one node's step was proved and explored; a protocol's safety is a property of the cluster                                                                                                           | G15: the network in `Core`, the cluster's step in Lean, its theorems, the cluster explored and replayed                                                                          |
| 5    | Assumptions             | The explorer was assumed adequate: stateright stops early without an `always` property, and did not scale where longshore's explorer did                                                                                                           | G14: exhaustive by construction, counted, with longshore's techniques                                                                                                            |
| 5    | Clarity                 | A fork named stateright would be confused with stateright once it diverges                                                                                                                                                                         | G14 and Decisions: `ultrastate_sweep`, its origin and license kept                                                                                                               |
| 5    | Logic                   | Merging states by symmetry is sound only if the step commutes with renaming nodes                                                                                                                                                                  | G15: proved in Lean before G14 merges                                                                                                                                            |
| 6    | Significance            | A two-state machine shows the method works but not what it is worth                                                                                                                                                                                | G16: the big three of consensus, each from its paper                                                                                                                             |
| 6    | Accuracy                | "No path to a panic" claimed more than G3 gave: a proved index still compiles to a bounds check, and `+` panics in one profile and wraps in the other                                                                                              | Decisions and G5: every operation printed in a form that cannot panic; the shipped binary checked                                                                                |
| 6    | Assumptions             | Refusing `Classical.choice` was proposed without asking what it would protect                                                                                                                                                                      | Decisions: choice cannot reach the generated code; the axioms that can make a proof unsound are refused instead                                                                  |
| 6    | Breadth                 | `Core` could not write the big three: no logs, no counting a quorum, no cluster size, no history for the proofs, no durable fields, nothing said of a full network or of a node's choices                                                          | G1: sequences, locals in loops, `Option`, record order, durable and ghost fields; G2: size parameters; G7: choices as event fields; G15: a full network loses, crash and restart |
| 6    | Implications            | Exhaustive exploration of three clusters on every pull request may not finish                                                                                                                                                                      | Decisions: bounds fitted to a budget; G8: step agreement over generated states, scripted scenarios; a `full` tier on a schedule as the last resort                               |
| 6    | Accuracy                | A model is faithful to its paper only as far as its differences are known                                                                                                                                                                          | G16: every departure listed with its reason; a paper's unbounded numbers bounded by an outcome of their own (Decisions)                                                          |
