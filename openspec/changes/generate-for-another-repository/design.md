## Context

The generator and its checks were built for UltraState's examples: a cluster of nodes that exchange messages, sized for
the model that tla-rs explores, and checked by scripts that know UltraState's folders. Longshore's pilot,
`generate-tcp-deadlines`, is a single state machine: a table that holds one deadline per slot. The program sizes the
table
at start, keeps times as `u64` nanoseconds, and calls the table on every pass of its event loop. The pilot is small on
purpose, so that each question below is answered on a component whose behaviour fits on one page.

## Goals / Non-Goals

**Goals:**

- Generate, check and prove a single state machine in a repository other than UltraState.
- Generate the core for production sizes from the specification that was checked at small sizes.
- Leave the output for UltraState's examples unchanged.

**Non-Goals:**

- Components that submit I/O inline, such as the HTTP pool or TCP's connection states. Their seam is a question for
  group A.
- Sizes chosen at run time in the generated types. The pilot's table has a limit fixed at generation and a size set
  by an event; see the Longshore design.
- Publishing UltraState's crates on crates.io.
- Comparing hand-written with generated code. The pilot does that in Longshore's tests; the follow-up change moves the
  tool into UltraState once it has been used once.

## Decisions

### D1 A machine is a model of its own

A root module without a cluster becomes the model `Init == node = InitNode`, `Next == \E e \in Event : node' =
Step(node, e).node`. The check crate explores it with `ultrastate_sweep` like a cluster: step agreement compares
`step` with tla-rs's `Step` on every reached node and every event, and `edges` compares successor sets. The receipt
names
the machine's model instead of a cluster's.

*Alternative:* require every specification to wrap its machine in a cluster of one. Rejected: it adds a message set that
means nothing for a table, and every receipt would claim checks of it.

### D2 One specification, two configurations

The checked configuration (`Model.cfg`) keeps the state space small enough to explore: for the table, three slots and
times 0..3. The production configuration (`Production.cfg`) sets the constants the program needs. The generator writes
the core from either with the same options. The check `same-but-constants` generates both into a scratch folder and
compares them: only `constants.rs` and the type aliases that the constants size may differ. The proofs cover every size,
the exploration covers the small one, and this check ties the shipped code to the checked code.

*Alternative:* const generics in the generated code. Rejected for now: the sizes also choose the integer types, which
const generics cannot.

### D3 Unsigned integers

A domain whose least value is 0 is stored in the narrowest unsigned type that holds it; intermediates keep the signed
interval arithmetic of today, widened where a value reaches past `i64`. For UltraState's examples, every domain that
starts at 0 already fits the signed type chosen today, and the examples keep their signed types: the option
`--unsigned` turns this on, and is off by default.

### D4 The step in place

`step_in_place(&mut Node, Event) -> Out` is the same arms as `step`, written to assign the fields they change instead of
building a new node; `Out` is `NodeOut` without the node. `step` stays and is what the checks compare with tla-rs; a
generated test compares the two on every node and event the check crate builds. The option `--in_place` turns it on.

### D5 The standalone manifest

`--manifest=standalone` writes `edition`, `rust-version`, `version`, `license` and `publish` from the production
configuration's companion file `crate.toml`, beside `config.path`, and names `ultrastate_tla`, `ultrastate_sweep` and
`ultrastate_reads` by `git = "https://github.com/ultragraphdb/ultrastate", branch = "main"`. The core keeps no
dependency at all, so a published crate can depend on it.

### D6 Scripts take a root

`--root` defaults to UltraState's root, so nothing changes for UltraState. Below it, the scripts find specifications by
`config.path`, and the receipt list is `<root>/conformance/receipts.tsv`. The proof gate reads the same `proof/` layout
as for the examples. The refused-errors list and the tla-rs pin belong to UltraState's checks, so the scripts read both
from the UltraState checkout that Cargo already holds for the check crate: both repositories check against the same
tla-rs and refuse the same errors.

## Risks / Trade-offs

- [Generated code for the examples changes by accident] → every new behaviour sits behind an option that is off by
  default; CI's regeneration check refuses any difference.
- [The production core differs from the checked one in more than its sizes] → the `same-but-constants` check in D2.
- [Unsigned arithmetic hides an underflow] → intermediates stay signed; the obligations already prove that every stored
  value lies in its domain.

## Open Questions

- Whether `same-but-constants` belongs in the generator or in a script. It runs the generator twice, so a script is
  simpler; the pilot decides.
