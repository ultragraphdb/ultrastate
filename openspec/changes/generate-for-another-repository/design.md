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

The model is a module `<Root>Machine` that extends the root and holds the variable `node`, `Init`, `Next` and the
invariant `TypeOK == node \in Node`. `ultrastate_tla` builds it in memory (`TlaModel::load_machine`), so no file holds it
and the configuration names no `INIT`, `NEXT` or `SPECIFICATION`. `InitNode` takes no parameter: a machine has one initial
state, and the generator refuses a check crate for an `InitNode(p)` without a cluster. The state and the action of the
exploration live in the check crate, so the core holds nothing but the machine.

*Alternative:* require every specification to wrap its machine in a cluster of one. Rejected: it adds a message set that
means nothing for a table, and every receipt would claim checks of it.

### D2 One specification, two configurations

The checked configuration (`Model.cfg`) keeps the state space small enough to explore: for the table, three slots and
times 0..3. The production configuration (`Production.cfg`) gives the integer constants the program needs.

The production sizes cannot go through the model. The pinned tla-rs holds an integer as an `i32`, as TLC does, and
refuses a larger one; and the generator lists every value of an integer domain, so a domain of 2^31 values took more than
50 GB and did not finish. So one run reads both: `gen --sizes=Production.cfg … Model.cfg …` loads the model, types it and
checks the obligations from `Model.cfg`, then prints the core with the constants of `Production.cfg` in place of the
model's.

- The generator reads the constants of `Production.cfg` itself, as `i64`. The file gives every integer constant that
  `Model.cfg` gives and nothing else; a missing or an additional constant is refused, so none keeps the model's value
  unseen.
- An integer domain is held as its runs of consecutive values, so an interval takes two numbers whatever its size and
  a set with gaps a run for each part. A domain written `a..b`, whose bounds are literals and integer
  constants under `+`, `-` and `*`, is an interval, computed without tla-rs and never listed.
- A definition that depends on a resized constant in any other way, such as a filtered set or an `IF` on a size, would
  be evaluated at the model's size. The generator refuses it and names the constant and the place. A definition reached
  through another counts, so `Slot == 0..Last` with `Last == MaxSlots - 1` is refused and `Slot == 0..(MaxSlots - 1)`
  is not. As a second guard, the evaluator of a resized model holds a text in place of each resized constant, with which
  tla-rs refuses to calculate. In the arms of `Step` a constant is a Rust constant, which may be used freely.
- A core printed with `--sizes` holds every domain without a gap as a range, whatever its size, and has no dense
  positions (`COUNT`, `index`, `from_index`) of a type that a resized constant sizes. A cluster whose messages a size
  changes is refused, as its set of messages needs those positions.

A core printed with `--sizes` differs in its text from one printed without, so the checked core is printed with the option
too, at the model's own sizes: `--sizes=Model.cfg` names the configuration itself. `--check_crate` is refused at any
other sizes, since tla-rs explores the model. So two runs write two cores with names of their own, and no workspace
holds two packages of one name:

- `gen --sizes=Model.cfg --check_crate --folder_out_name=x_model … Model.cfg verify/x/out` writes the checked core
  `x_model` and its check crate `x_model_check`, neither published;
- `gen --sizes=Production.cfg --folder_out_name=x … Model.cfg crates` writes the shipped core `x`.

The generator does not check an `ASSUME` at the production sizes; the proof states what it assumes of the constants.

The script `same-but-constants.py` takes the folders of these two cores, `x_model` and `x`, refuses them unless they come
from the same specification, model and options, and compares them token by token, without comments and layout. An integer
literal may differ only as one size does: the pair must be the value of the same constant, of the same bound of an
interval `a..b`, or the number of values of the same interval, which is an array's length, in the two configurations.
The storage type of `Int` may differ. Anything else is refused. The proofs cover every size, the exploration and the
obligations cover the small one, and this check ties the shipped code to the checked code.

A pair of numbers does not say which constant it belongs to: with `MaxSlots = MaxTime = 3` in the model, 3 and 65,536
would pass in the place of `MaxTime`. So the script generates a third core into a temporary folder, at sizes that give
every constant, bound and length a number of its own. The number in the third core says what the place stands for, and
the two other literals must be its values. The check does not regenerate the two cores: `check-generated.py` does.

*Alternative:* const generics in the generated code. Rejected for now: the sizes also choose the integer types, which
const generics cannot.

*Alternative:* wider integers in tla-rs. Rejected: it is another project's choice to agree with TLC, and the domains
would still be listed.

### D3 Unsigned storage, computed in `i64`

A core has one storage type, the alias `Int`, and computes in `i32`; an expression that may leave `i32` is refused. With
`--unsigned`, `Int` is the narrowest unsigned type that holds every stored value, and expressions compute in `i64`, so a
stored value lies in `0..2^63-1` and an expression that may leave `i64` is refused as one that may leave `i32` is today.
A domain with a negative value is refused under `--unsigned`, and named. Both cores of D2 compute in the same type, so
their arms are the same text. The option is off by default, and the examples keep their types.

A field is read through the helper `widen`, since `i64` has no `From<u64>`, and `ultrastate_reads` follows a getter
through that one function only. With `--unsigned` the bitset `Set` is a `u128` that admits elements in `0..64`, whatever
the sets hold: the check crate implements a trait for `Int` and one for `Set`, so the two must differ, and a `Set` that
followed the sizes would make the two cores of D2 differ in more than `Int`.

*Alternative:* a storage type for each domain. Rejected for the pilot: the table's nodes hold times, and one smaller
field beside 65,536 times saves nothing.

### D4 The step in place

`step_in_place(&mut Node, Event) -> Out` is the same arms as `step`, written to assign the fields they change instead of
building a new node; `Out` is `NodeOut` without the node. `step` stays and is what the checks compare with tla-rs. The
option `--in_place` turns it on.

The generator derives it from the functions of `step`: a function that gives a `NodeOut` gets a version that takes
`&mut Node`, and one that reads a node gets a version that takes `&Node`. A field that an update reads after writing it
is read before the first update. A next node without a form of its own, such as one bound by a `LET`, is computed as
`step` computes it and assigned whole, which copies the node; the table of longshore's pilot has none.

Wherever the check crate compares `step` with tla-rs, it also compares `step_in_place` with `step`: on every pair an
exploration applies, and on every pair the obligations admit. The generated tests of the check crate run the first,
bounded. `ultrastate_reads` analyses `step` alone, so for a pair that no check builds, the agreement of the two rests on
the derivation.

### D5 The standalone manifest

`--manifest=standalone` writes `edition`, `rust-version`, `version`, `license` and `publish` from the file `crate.toml`
beside the specification's `config.path`, and names `ultrastate_tla`, `ultrastate_sweep` and `ultrastate_reads` by
`git = "https://github.com/ultragraphdb/ultrastate", branch = "main"`. The core keeps no dependency at all, so a
published crate can depend on it. The manifests state no lints, and the code is formatted for the stated edition, 2021
or 2024, so the other repository's `cargo fmt` leaves it as it is.

`crate.toml` gives each key once, as a line of a manifest does. Its hash enters the headers' `Inputs:` line, so an edit
shows up as a crate to generate again. `publish` holds for the shipped core: a check crate is never published, nor is the
core that `--sizes` and `--check_crate` print at the model's sizes, a copy of the shipped one for the checks.

### D6 Scripts take a root

`--root` defaults to UltraState's root, so nothing changes for UltraState. Below another root, the scripts find
specifications by `config.path`, wherever they lie, leaving out `target` and hidden folders; in UltraState they keep to
`examples/`. The proof gate reads the same `proof/` layout as for the examples.

The binary `ultrastate_receipts` reads the receipt list, the lists of refused errors and the pins from the root, so a
record can be compared without an UltraState checkout. Another repository has neither tla-rs in its `Cargo.toml` nor
`scripts/proof-gate.py`, so it states the pins in `conformance/pins`, a line `tla-rs = <commit>` and a line
`tlapm = <commit>`; the binary reads that file where it exists, else the two places UltraState has.

Both repositories must still check with the same tools and refuse the same errors. So the root holds byte-for-byte copies
of `conformance/refused/checks.txt` and `proofs.txt`, and the scripts, which run from an UltraState checkout, refuse a
root whose lists or pins differ from that checkout's, naming the file. The gate plants its errors from UltraState's own
fixtures, whatever the root.

## Risks / Trade-offs

- [Generated code for the examples changes by accident] → every new behaviour sits behind an option that is off by
  default; CI's regeneration check refuses any difference.
- [The production core differs from the checked one in more than its sizes] → the `same-but-constants` check in D2.
- [Unsigned arithmetic hides an underflow] → intermediates stay signed (D3); the obligations check at the model's sizes,
  and the proof's type invariant at every size, that a stored value lies in its domain.
- [Reading a domain as an interval changes the examples' code] → an interval and the list of its values print the same
  code without `--sizes`; CI's regeneration check refuses any difference.
- [A resized constant reaches tla-rs at the model's size unseen] → the generator refuses every such definition (D2), and
  a test plants one.

## Open Questions

- Whether the pilot's scans over 65,536 slots print to code that is fast enough. The pilot's benchmark answers it.
