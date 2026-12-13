# ultrastate_tla

Reads a TLA+ specification through bbcvc's `tla-rs` and checks that it stays in
`TLA-core`, the subset the generator turns into Rust.

## What it does

- `TlaModule::read` parses and resolves a specification without a model
  configuration. A process may read any number.
- `TlaModel::load` loads a specification under its `.cfg`, binds the constants
  and builds an evaluator. A process holds one model, because `tla-rs` orders
  strings for the whole process. The held model may load again while its files
  are unchanged.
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

## Sequences

`tla/BoundedSeq.tla` defines `BSeq(S, n)`, the sequences over `S` of length at
most `n`. A spec copies the file unchanged into its `lib/` folder, where
`tla-rs` finds library modules, and extends `BoundedSeq`. The typer refuses a
`BSeq` defined any other way and a capacity that is not a constant.

## Example

```rust,ignore
let module = TlaModule::read(Path::new("spec/SynodPriest.tla"))?;
let check = SubsetCheck::node(&module);
for refusal in check.refusals() {
    eprintln!("{refusal}"); // as: Spec.tla:12:5: the domain Nat has no upper bound
}
let model = TlaModel::load(Path::new("spec/MCSynodCluster.cfg"))?;
let types = NodeTypes::read(&model)?;
```

## Tests

`cargo test -p ultrastate_tla`. Each test binary holds one model; the binaries
`types_cases_tests` and `obligations_cases_tests` run each case in a child
process of their own.
