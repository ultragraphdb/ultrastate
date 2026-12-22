# ultrastate_tla

Reads a TLA+ specification through bbcvc's `tla-rs` and checks that it stays in
`TLA-core`, the subset the generator turns into Rust.

## What it does

- `TlaModule::read` parses and resolves a specification without a model
  configuration. A process may read any number.
- `TlaModel::load` loads a specification under its `.cfg`, binds the constants
  and builds an evaluator. A process holds one model, because `tla-rs` orders
  strings for the whole process. Loading the held model again, while its files
  are unchanged, returns a clone of it. `TlaModel::load_configurations` loads one
  module under several configurations whose constants order strings alike.
- `SubsetCheck::node` and `SubsetCheck::cluster` name each construct outside
  `TLA-core` and where it stands: unbounded domains, recursion, temporal
  operators, `ENABLED`, unbounded quantifiers and `CHOOSE`, primes in a node,
  and standard operators that are not pure functions, such as `RandomElement`.
- `NodeTypes` and `ClusterTypes` give `Node`, `Event`, `Message` and the cluster
  variables finite types, each domain with its bounds and its sentinel.
- `Obligations` checks that every arm of `Step` evaluates, keeps the node in
  `Node` and sends at most the outbox's capacity of messages: `n` when
  `NodeOut == [node : Node, out : BSeq(Message, n)]` declares it, and one
  otherwise. An `EXCEPT` at a key outside the domain of the function or
  sequence it updates fails the check, where TLA+ leaves the value unchanged.

## The oracle

`Oracle::new(&model)` evaluates a cluster specification whose root module
defines `Step`, `InitNode`, `Init`, `Next`, `Node` and `Event`, as
`MCSynodCluster` does by extending the priest:

- `step(node, event)` is `Step(node, event)`, refused unless the node is in
  `Node` and the event in `Event`;
- `init_node(id)` and `init_nodes("Priest")` give `InitNode`;
- `init_states()` and `successors(state)` give the states of `Init` and the
  successors under `Next`, one value per variable in `variables()` order,
  repeats included;
- `apply(name, args)` applies any module-level operator.

An operator is applied by evaluating its body with its parameters bound to the
arguments, in the model the process holds; no wrapper module is written. Every
failure is an `OracleError` naming the definition and the values. The oracle is
`Send` and `Sync` and keeps no cache of its own.

`Value` is `tla-rs`'s value, re-exported. `Value::Int`, `Value::Bool`,
`Value::str` and `Value::tuple` build values directly. The oracle's `record`,
`set` and `function` build the values that sort their parts, so they are built
after the model has set `tla-rs`'s order of strings. Values compare with `Value::equals`, which compares
records by value, not by printed field order. `ValueKey` makes a value a hash
key: it hashes by `tla-rs`'s fingerprint and compares by `Value::equals`.

`TlaModel::eval_in` refuses an expression that reads a parameter of its
definition, a variable bound around it, or a `LET` definition, and names what it
reads.

## Sequences

`tla/BoundedSeq.tla` defines `BSeq(S, n)`, the sequences over `S` of length at
most `n`. A spec copies the file unchanged into its `lib/` folder, where
`tla-rs` finds library modules, and extends `BoundedSeq`. The typer refuses a
`BSeq` defined any other way and a capacity that is not a constant.

## Folders

A model's root module is the `.tla` file of its configuration's stem, beside it. The modules it uses
resolve from that folder and its `lib/`, then from the `spec` and `lib` folders that the nearest
`config.path` above names. That file holds every folder of a specification, each from its own:

```text
spec = spec
config = spec/config
lib = spec/lib
paper = paper
out = out
```

`SpecPaths` reads it.

## Example

```rust,ignore
let module = TlaModule::read(Path::new("spec/SynodPriest.tla"))?;
let check = SubsetCheck::node(&module);
for refusal in check.refusals() {
    eprintln!("{refusal}"); // as: Spec.tla:12:5: the domain Nat has no upper bound
}
let model = TlaModel::load(Path::new("spec/config/MCSynodCluster.cfg"))?;
let types = NodeTypes::read(&model)?;
let oracle = Oracle::new(&model)?;
let result = oracle.step(&node, &event)?; // [node |-> ..., out |-> ...]
```

## Tests

`cargo test -p ultrastate_tla`. Each test binary holds one model; the binaries
`types_cases_tests` and `obligations_cases_tests` run each case in a child
process of their own.
