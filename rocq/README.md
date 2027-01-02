# Rocq proofs

`lib/` is the shared library, under the logical name `UltraState`. The proof of a specification lies in the folder `rocq/`
beside its `spec/`; `rocq_gen` writes the files below `rocq/out/`.

| File in `lib/` | What it holds |
|---|---|
| `Ranges.v` | integer ranges as lists, `CHOOSE` over a range, least and greatest elements |
| `Majority.v` | the members `0..N-1`, sets of them, majorities, and that two majorities meet |
| `Update.v` | `[f EXCEPT ![k] = v]` |
| `Finite.v` | propositions decided by a Boolean function, subsets, unions of comprehensions |
| `Sequences.v` | `Len`, `s[i]` and what Exec.v needs of them: sequences as lists |
| `Tables.v` | a function on a range as the list of its values: what a message holds of a function or a set |
| `Cluster.v` | reachable states, the successors of a cluster's state, the next state as sets and as lists |
| `Tactic.v` | the parts of the proof tactic that name nothing of a specification |

`step/` is a library of its own, under the logical name `UltraStep`: what the lemmas about the `Step` of a
[Rust core](#the-rust-core) are stated and proved with. No proof record names it; the receipt of a core does.

| File in `step/` | What it holds |
|---|---|
| `Step.v` | `kept_or_same`; that `find`, `choose`, `existsb`, `forallb`, `card`, `majb`, `subsetb`, `tabulate` and `flat_map` give the same on functions that agree on their list; the proof scripts of `Step_reads`, `Step_closed`, `Domain_read` and `Step_index` |
| `Cover.v` | `cover1` and `cover2`, which decide that a list of cases covers a list of keys, their lemmas, and the proof scripts of `key_in` and `Cover` |

`cluster/` is a library of its own, under the logical name `UltraCluster`: what the lemmas of a covering search
are proved with, and what [the states of an exploration](#the-states-of-an-exploration) are compared with. A state
covers another where its node at each member is equal by `NodeEq`, it holds every message of the other, and each
history holds the same. No proof record names it.

| File in `cluster/` | What it holds |
|---|---|
| `Equal.v` | that a decided proposition holds or does not, of one element of a list and of all; the proof scripts of `NodeEq_refl`, `NodeEq_sym`, `NodeEq_trans` and `Step_NodeEq_<Arm>` |
| `Covering.v` | the proof scripts of `Covers_refl`, `Covers_trans`, `Take_covers`, `Next_covers`, `Still_all` and `<Property>_covered` |
| `Compare.v` | `alike`, which compares two lists place by place and then as sets; `compare`, the verdict on the states of a file, and `compare_agree`, what a verdict of agreement says; the tactic `computed_once` |

The lemmas of one specification are stated over its `Spec.v` and `Exec.v`, a file for each:

| File | Lemmas |
|---|---|
| `Names.v` | `EventDomain`, the domain of an event, and the tactic that unfolds the definitions `Step` names: the file of that name beside a core |
| `Covers.v` | the definitions `Covers`, `StateOK`, `Offered` and `Still`: an offered event that leaves the node and adds no message leaves each history |
| `Order.v` | `NodeEq` is reflexive, symmetric, transitive and decided; `Covers` is reflexive and transitive |
| `NodeEq_<Arm>.v`, `NodeEq.v` | `Step_NodeEq`: `Step` on equal nodes gives equal nodes and the same messages |
| `Take.v`, `Next.v` | `Take_covers` and `Next_covers`: where `st2` covers `st`, decides its network, and is `StateOK` and `Still`, a step of `st` is a step of `st2` to a state that covers the next, or `st2` covers the next |
| `Still.v` | `Still_all`: every `StateOK` state is `Still`, for `still proved`; or `Still_computed`: a state on which `stillX` of `Exec.v` computes `true` is, for `still computed`. The fixtures `still-from-invariant` and `search-without-line-still` hold `Still_invariant`, which `rust_gen` does not write and the gate refuses |
| `Covered_<Property>.v` | `<Property>_covered`: the property of a state holds in each state that it covers |

`rust_gen --files=<folder> <rocq folder>` writes these files into `<folder>/covering/`, with a `files.txt` that
names them in the order of compiling, where `rocq/core.txt` declares `search covering`. `Covers.v` states `Still`
from the conjunct of each history in `Take`, as Rocq prints it, under the index domains of `StateXOK`; `rust_gen`
reads no term of a history, and Rocq refuses the file whose script does not close. `Still.v` follows the line
`still`, and each line `covered` gives a file `Covered_<Property>.v`. `rust_gen` refuses `still invariant`, a
single machine, a cluster without a history, and a property without `<Property>_explored` in `Exec.v`. The script
does not prove `<Property>_covered` of a property that says `exists` over a history that is a set: its proof stands
in `rocq/cluster/hand/Covered_<Property>.v`, under the generated statement. `CoveringImpl` of `ultrastate_rust` writes the `impl` of
`ultrastate_sweep::Covering` for a model of the generated cluster, whose `rests_on` names `Next_covers` and each
`<Property>_covered`.

`scripts/rocq-cluster.sh` compiles these files for each specification of `conformance/fixtures/cluster`, a proof
in `hand/` under the generated statement, and fails unless Rocq accepts each file and refuses the planted ones:
a history that reads the network, a property that asks for a message, and `Next_covers` without `Still`. Beside
each planted lemma, `Refuted.v` proves it false.

### The gate on a covering search

`scripts/rocq-gate.sh --covering FOLDER` tries these lemmas for a folder that holds a specification's `rocq/`.
`rocq/core.txt` declares `search covering`, `covered <Property>` for each property the search keeps, and how
`Still` is established. The script has `rust_gen --files` write the lemma files into the build folder,
`target/rocq/<folder>/core/covering/`, and the gate, `ultrastate_receipts gate --covering FOLDER --files DIR`, reads:

| File | Holds |
|---|---|
| `rocq/core.txt` | what is declared of the search |
| `rocq/out/Spec.v`, `rocq/out/Exec.v` | the specification and its executable form; `rocq/Spec.v` and `rocq/Exec.v` where the specification is written in Rocq |
| `DIR/covering/files.txt`, `DIR/covering/<File>.v` | the lemma files, in the order of the list |
| `rocq/cluster/hand/<File>.v` | proves by hand the lemmas of the lemma file `<File>.v`, each under its name |

The proofs by hand of a search lie in `rocq/cluster/hand/`, beside `rocq/hand/` of the proof record and
`rocq/core/hand/` of the core. No file below `rocq/cluster/` is a file of the proof record or of the core, so a
change of one leaves both current.

`scripts/rocq-gate.sh FOLDER` tries the search after it accepted the core, on the lemma files that `rust_gen
--files` wrote with those of the core. A core that is not accepted leaves the search untried.

A folder with a `fixture.txt` is laid out as those of `conformance/fixtures/cluster`, with its lemma files in
`lemmas/` and its proofs by hand in `hand/`. Its file `core.txt` holds what the specification's `rocq/core.txt`
declares of the search.

The gate compiles each lemma file under the caps, in the order `rocq dep` gives, and a proof by hand before the
lemma file whose statements it proves. It writes no receipt, and tries the lemmas again at each run.

The gate trusts no definition of the lemma files. It has Rocq print the record `State` and `Init`, and writes
`Covers` and `StateOK` itself: `NodeEq` of the nodes at each member, every message of the covered state, the same
elements in a history that is a set, and `=` for one that is a sequence. `Init` gives what the record does not:
the members, and the domain of each index of a set that is held at each index. Each claim is a file of the gate
that states a lemma about these two definitions, by full names, before the lemma file that proves it is loaded:

| Claim | Proved by | What the gate states |
|---|---|---|
| `Covers` | `reflexivity` | `Covers` and `StateOK` of `Covers.v` are the gate's: every other claim waits for this one |
| `Covers_refl`, `Covers_trans` | `Order.v` | `Covers` is reflexive and transitive |
| `Next_covers` | `Next.v` | the step of `st` in `st2`, where `st2` covers `st`, decides its network, and is `StateOK` and `Still` |
| `Still` | `Still.v` with `Next.v` | the same step without `Still`, as `core.txt` declares it |
| `<Property>_covered` | `Covered_<Property>.v` | the property holds in `st` where it holds in a state that covers `st` |

`Still` holds the terms of the histories, which the gate does not write from the fields of `State`. So
`Next_covers` names `Still` of `Covers.v`, and the claim `Still` states the step without it, so that no definition
of `Still` is trusted: one that asks too little leaves `Next_covers` unproved, and one that asks too much leaves
the lemma of `Still.v` unproved.

| Line of `core.txt` | Lemma of `Still.v` | The claim `Still` |
|---|---|---|
| `still proved` | `Still_all : forall C st, StateOK st -> Still st` | the step of every `st2` that decides its network and is `StateOK`, and of `den sx2` where `StateXOK sx2` |
| `still computed` | `Still_computed : forall C sx, stillX sx = true -> Still (den sx)` | the step of `den sx2` where `StateXOK sx2` and `stillX sx2 = true` |
| `still invariant <Name>` | | refused: a covering search does not show a kept state reachable |
| none | | refused: `Next_covers` is false unless the state that covers is `Still` |

For a state `den sx2` the gate proves two lemmas itself: `StateXOK sx2` gives `StateOK (den sx2)`, by the first
two parts of `StateXOK`, and the network of `den sx2` is decided, by `Message_eqb_ok`. Where the declaration of
`Still` is refused, the gate tries every other claim and does not compile `Still.v`.

The search is proved where Rocq accepts every lemma file and every claim, each on no axiom or on those of
`rocq-axioms.txt` alone: the claim `Still` and the lemma of each declared property among them. The self-test of
the gate proves the fixtures `paxos_single`, `paxos_multi` and `still-computed`, and refuses, each for the reason
of its line in `conformance/refused/cluster.txt`: the planted fixtures above; `covers-without-history`, whose
`Covers.v` leaves a history out; `still-says-less`, whose `Still_computed` does not conclude `Still`;
`still-from-invariant`, Viewstamped Replication with `still invariant VsrInv`. The lemma files of the last one are proved.

`scripts/rocq-gate.sh --self-test` then proves the search of each specification of `conformance/fixtures/covering`
on the lemma files that `rust_gen` writes at that run: `paxos_single` and `paxos_multi`, which declare `still
proved`, and `vsr`, which declares `still computed`. Each holds a `rocq/` as an example does:
`core.txt`, `proof.txt` and `out/Spec.v` of the example of its name, and the `out/Exec.v` that `rocq_gen` writes
under that `core.txt`, with `stillX` where it declares `still computed`.

### The gate on the restart of a node

Where `rocq/core.txt` names a restart event, `restart <Event>`, `rust_gen` writes a node crate that stores some
fields of a node and restarts it from them, and `rust_gen --files` writes three lemma files, which
`lemmas/program.txt` names. The third, `Restart_agrees.v`, compares the guard of the restart with what the tests of
the node crate expect of `Core::restart`, on the nodes of the cases of the arm of the restart event. Those cases are
`cases_<Event>` of `Cover_<Event>.v`, which the check program of the core writes beside the lemma files.

`scripts/rocq-gate.sh --program FOLDER` has `rust_gen --files` write the lemma files into the build folder,
`target/rocq/<folder>/core/lemmas/`. For the cases it builds a check program of its own: `rust_gen` writes the crate
of the core into `target/rocq/<folder>/check/`, with the options that the committed crate records, `rustc` compiles
its check program, and that runs for the arm of the restart event alone and writes `Cover_<Event>.v`. No crate of
the folder is compared. After an accepted core the file is there, written by the check program of the committed
crate. The gate, `ultrastate_receipts gate --program FOLDER --files DIR`, reads:

| File | Holds |
|---|---|
| `rocq/core.txt` | the restart event, and the sizes of the core: its one line `instance` |
| `rocq/out/Spec.v` | the specification; `rocq/Spec.v` where it is written in Rocq |
| `out/<name>_node/src/**/*.rs` | the node crate of the core `<name>_core`: its file with `fn restored(` |
| `out/<name>_node/tests/**/*.rs` | the tests of the node crate: their one file with `::restart(&node)` |
| `DIR/lemmas/program.txt` | must name `Restart_stored.v`, `Number_kept.v` and `Restart_agrees.v`, and no other file |
| `DIR/lemmas/Names.v`, `Restart_stored.v`, `Number_kept.v`, `Restart_agrees.v` | the lemma files |
| `DIR/lemmas/Cover_<Event>.v` | the cases of the arm of the restart event; without it no lemma is tried |

The gate does not take the statements of the lemma files as they are. It has Rocq print the record `Node`, `NodeEq`
and `InitNode`, and reads in the node crate which fields `restored` takes from the stored bytes: each argument of
`Node::try_new` that does not begin with `first.`, but for the number. In the tests of the node crate it reads the
table `RESTARTS` that they hold `Core::restart` to, each row the values of some fields and whether the event restarts
a node that holds them, and the getters `word(node.<field>())` by which they look a row up; tests without a table
expect the event of every node, which is a table of one row without a value. From these it writes its own
statements, each in a file that Rocq compiles once the lemma files that it names are accepted:

| Claim | Proved from | The gate's statement |
|---|---|---|
| `Restart_stored` | `Restart_stored` of `Restart_stored.v` | two nodes within their domains that `Agree` have the same guard; where it holds, the restart event gives both the same messages and nodes that are `NodeEq`; where it does not, the event keeps the node and sends nothing |
| `Number_kept` | `Number_kept` of `Number_kept.v` | `Step` keeps the number of every node on every event |
| `Number_set` | `Number_set` of `Number_kept.v` | `InitNode p` has the number `p` |
| `Restart_agrees` | `Restart_agrees` of `Restart_agrees.v` | the cases of the arm hold a node; for each of their nodes a row of the table holds its values, and each such row says what the guard gives at the sizes of the core; each row holds the values of a node of the cases; and at every size the guard gives the same on two nodes with the same values |

`Agree a b` is the conjunction of the parts of `NodeEq` for the number and for each stored field, as Rocq prints
them, so a function field is compared on the domain that the specification gives it. The number is the field that
`InitNode` sets to its parameter. A claim holds where Rocq accepts its file and it rests on no axiom, or on axioms
of `rocq/rocq-axioms.txt` alone: a lemma that is admitted leaves its claim open.

`Restart_agrees` is stated of `guarded`, which the gate writes: the values of a node by which the tests look the
table up, in the order of a row, a truth value as 0 or 1. A getter of the tests is that of the one field of `Node`
whose name has its letters and digits, and that field holds an integer or a truth value. The statement takes
`Restart_guard` of `Restart_stored.v`, the nodes of `cases_<Event>` of `Cover_<Event>.v`, and the sizes of
`core.txt`. Rocq computes its first three parts, and the proof rests on `Restart_agrees` of the lemma file as a
proof of `true = true`. The gate proves the last part itself: two nodes with the same values differ in no field that
the guard reads. With it, the guard on a node is what the table says of the values of that node.

Three parts rest on `rust_gen`. The guard: the statements take `Restart_guard` of `Restart_stored.v` and require of
it that the stored fields decide it, that the event changes nothing where it is false, that the stored fields decide
the restarted node where it is true, and that it is what the table says. The cases: `Restart_agrees` takes the
nodes of `Cover_<Event>.v` and requires that there is one and that they reach each row of the table. The tests of
the node crate: the gate reads their table and by which getters they look it up, and does not run them. That they
compare `Core::restart` with the row of each restored node, that a getter returns the field of its name, and that
`word` gives 0 and 1 for a truth value is what `rust_gen` writes, and the tests of the node crate run it.

The gate writes no receipt for the restart. `RocqGate::program` returns a `Restarted`: the list, each lemma file,
the cases and each claim with its outcome, the stored fields that `Restart_stored` was stated for, and the fields
and the number of rows of the table that `Restart_agrees` was stated for.

```sh
scripts/rocq-gate.sh --program conformance/fixtures/covering/vsr      # the lemma files that rust_gen writes
scripts/rocq-gate.sh --program conformance/fixtures/program/reset     # a folder with a fixture.txt
```

`scripts/rocq-gate.sh FOLDER` tries the restart after the core is accepted, and `--self-test` tries it for each
specification of `conformance/fixtures/covering`, each of which names a restart event and holds two files of its
node crate: the one that restores a node, and the one of its tests that restarts a restored node.

A folder with a `fixture.txt` holds `core.txt`, `Spec.v`, `restored.rs` and `restarts.rs`, the two files of the node
crate, and `lemmas/` with `Cover_<Event>.v` among the lemma files; a line `base NAME` puts the files of the folder
`NAME` beside it below its own. `conformance/fixtures/program/reset` is the counter with an event `Reset`, which
forgets of whom a server heard: the node crate stores `count`, which the restart keeps, and `heard`, which its guard
alone reads. Its tests hold `Core::restart` to a table of three rows by `heard`, and the six nodes of the cases reach
each. The self-test proves it and requires each planted error to end as its case says:

| Fixture | Error | Ends as |
|---|---|---|
| `kept-field-left-out` | `Restart_stored` without `count` | Rocq refuses `Restart_stored.v` |
| `guard-field-left-out` | `Restart_stored` without `heard` | Rocq refuses `Restart_stored.v` |
| `number-changed` | `Tick` changes the number | Rocq refuses `Number_kept.v` |
| `number-kept-of-restart-alone` | the same, with `Number_kept` stated of `Reset` alone | the gate's `Number_kept` is refused |
| `list-names-another-file` | `program.txt` names a fourth file | the list is refused, no lemma is tried |
| `list-names-one-file-less` | `program.txt` names `Restart_stored.v` alone | the list is refused, no lemma is tried |
| `lemma-admitted` | `Restart_stored` is admitted | the claim `Restart_stored` is open |
| `lemma-on-axiom` | `Number_kept` rests on an axiom of its file | the claim `Number_kept` is open |
| `crate-stores-less` | the node crate takes `heard` from the initial node | the gate's `Restart_stored` is refused |
| `stored-says-less` | `Restart_stored` concludes nothing of `heard` | the gate's `Restart_stored` is refused |
| `table-row-flipped` | a row of the table says otherwise than the guard, in the tests and in `Restart_agrees.v` alike | Rocq refuses `Restart_agrees.v` |
| `table-other-than-lemma` | the same row, in the tests alone | the gate's `Restart_agrees` is refused |
| `row-never-reached` | a row that no node of the cases holds, in the tests and in `Restart_agrees.v`, which does not state that each row is reached | the gate's `Restart_agrees` is refused |
| `table-without-guard-field` | the tests and `Restart_agrees.v` look the table up by the number alone, and the cases hold the nodes of one `heard` | the gate's `Restart_agrees` is refused |
| `list-without-restart-agrees` | `program.txt` names `Restart_stored.v` and `Number_kept.v` alone | the list is refused, no lemma is tried |
| `agrees-admitted` | `Restart_agrees` is admitted | the claim `Restart_agrees` is open |

In `lemma-admitted`, `lemma-on-axiom`, `crate-stores-less`, `stored-says-less`, `table-other-than-lemma`,
`row-never-reached`, `table-without-guard-field` and `agrees-admitted` Rocq accepts every lemma file. No list of
`conformance/refused/` names these errors yet.

## The states of an exploration

Rocq decides whether the Rust cluster of a specification is the `nextX` of `Exec.v`, on the states that an
exploration kept at its end. The check program writes each kept state with the successors that `next` gave and what
each predicate returned. Rocq decides the domains on the text of the state, computes `nextX` and each `<Property>X`
on the state, and accepts it where the text lies inside the domains, the successors are the same set and the truth
values the same. Three kinds of file, in the folder `states` of the files of the core, compiled as `Proof` beside
`Spec.v` and `Exec.v`:

| File | Written by | Holds |
|---|---|---|
| `Text.v` | `rust_gen --files=<folder>`, where `rocq/core.txt` names a cluster of nodes | for one specification at the sizes of `rocq/core.txt`: the instance `sizes'` of `Constants`, the types of the text and what reads them, the decision `inside'` of the domains, the equality `state_same'` of two states, and `compare'`, the verdict on a file |
| `Start.v` | the check program | `init'`, the state that `init` gave, and `init_agrees : inside' init' && state_same' (read' init') initX = true` |
| `States_<k>.v` | the check program | 5,000 kept states in the order of the exploration, the last file the rest: the place `p` of the file `k` is the kept state `5000 * (k - 1) + p`, both from 0 and `k` from 1 |
| `states.txt` | the check program | the search, `full` or `covering`, the counts of the states, the files, the states a file and the steps; for a covering search a line `conditions Next_covers` and a line `covered <Property> <Property>_covered` for each property that it preserves; and a line `violated <Property>` for each property that a state violates |

The check program is the binary of the generated crate, built with the feature `explore`, which adds the one
dependency `ultrastate_sweep`. The dependency is optional: a workspace gives it, and a crate written with
`--manifest=standalone` takes it from the repository of UltraState, at the branch `main`. `<crate> <folder> states
[<n>]` explores the cluster, in full or with the covering search that `rocq/core.txt` declares, writes the kept
states `n` to a file, 5,000 without `n`, in the place of the files of states that the folder holds, and reads them
back; `<crate> <folder> read [<n>]` explores and reads the files back without writing them. Both print the report of
the sweep before what was read. An exploration in full keeps each state that it expanded, on one thread, so that two
runs write the same bytes. A covering search is the `impl` of `ultrastate_sweep::Covering` that `CoveringImpl`
writes from the lemma files of the search, and no other: its report and `states.txt` name `Next_covers` and each
`<Property>_covered`, which the search rests on. A single machine has no states as text, and its crate no feature.

A file of states has this text and nothing else, after one comment:

```coq
From Stdlib Require Import ZArith List Bool.
From UltraCluster Require Import Compare Written.
From Proof Require Import Spec Exec Text.
Open Scope Z_scope.

Definition n1' : Node' := (mkNode' 0 (-1) 0 (-1) (-1) (-1) Trying (f_Node_prevVotes' ... ) (st' 0) (st' 0) (-1)).
Definition m1' : Message := (NextBallot 0 0).
Definition w1' : L2' := (C2' m1' (C2' m2' N2')).
Definition h1' : L6' := (C6' N5' (C6' (C5' 0 1 N5') (C6' N5' N6'))).
Definition w2' : L2' := N2'.
Definition c1' : Cases' :=
  (Case (state' n1' (C3' n2' (C3' n3' N3')) w1' h1')
  (Change' 0 n4' w2' Kept_votes' (Change' 1 n5' w3' (Now_votes' h2') NoMore')) (Truth true (Truth true Told))
  (Case ... Done)).
Definition cases' : list Cases' :=
  (cons c1' (cons c2' nil)).

Lemma states_agree : compare' cases' = Agree 5000 21567.
Proof. computed_once. Qed.
Print Assumptions states_agree.
```

- **A value** is a term without notation. A message is written as the cases of the [Rust core](#the-rust-core)
  write it: the constructor with its fields in order, an integer below zero in parentheses, a function on a range as
  its first value and the list of the others. A list is `(C<i>' a (C<i>' b N<i>'))` and `N<i>'` where it is empty;
  `C<i>'` of a list of tuples takes the parts of a tuple. `Text.v` defines each `C<i>'` and `N<i>'`.
- **A node** that holds a subset of a range is written as the record `Node'` of `Text.v`, by `mkNode'`: the fields of
  `Node` in order, each subset as `(st' mask)`, a term of the type `Bits` of `rocq/cluster/Written.v`, and each
  function to subsets as a function to masks. `read_Node'` gives the node that the text stands for. A node without
  subsets is written as itself.
- **A name** stands for each value that states share: `n<j>'` for a node, `m<j>'` for a message, `w<j>'` for a list
  of messages, the empty one too, `e<j>'` for a record of a history and `h<j>'` for the value of a history, with
  `e<k>_<j>'` and `h<k>_<j>'` for the history `k` after the first; `j` from 1, each defined before the first
  definition that uses it, so that a file holds a value once.
- **A state** is `(state' ...)`, a term of the type `State'` of `Text.v`: the node of the least member, the list of
  the nodes of the members after it, the messages, each once, and each history in the order of the fields of
  `StateX`. `read'` gives the state that the text stands for. A state has no name: it is the first argument of its
  `Case`, and its place is its number among the `Case` of `c1'`, `c2'`, ... from 0.
- **The successors of a state** are a list of `Change'`, ended by `NoMore'`, each successor as what changed in its
  parent: the member that stepped, with its node; the list of the messages that the parent lacks; and for each
  history `Kept_<v>'` where it is the parent's and `(Now_<v>' value)` where it is not. Each successor stands once,
  under the first event that leads to it.
- **The truth values** are `(Truth b (Truth b' Told))`: what each predicate returned in the state, in the order in
  which `truths'` of `Text.v` lists the properties, which is that of `proof.txt`.
- **The cases** stand 50 to a definition `c<j>'`, and `cases'` lists the definitions in order.
- **The counts** stand in the lemma, which is the last of the file: `Agree n s` with `n` the states of the file and
  `s` the steps that the cluster took from them, the events of a node for which `next` gave a successor.

`compare'` gives the verdict of a file. `Agree n s` says that Rocq counted `n` states and `s` successors in the lists
that `nextX` gave, one for each step, and that each state agrees; `agree_means` of `Text.v` proves what that says,
from `compare_agree` of the library. Otherwise the verdict names the first state that differs by its place:

| Verdict | The state at the place `p` |
|---|---|
| `Differs p Outside` | is written with a value outside a domain: `inside'` is false on its text |
| `Differs p NotStill` | is one on which `stillX` is false |
| `Differs p (Property k)` | is written with another truth value of the property `k` than `<Property>X` computes |
| `Differs p (Extra k)` | has a written successor, the one at the place `k`, that `nextX` does not give |
| `Differs p (Missing k)` | lacks the successor at the place `k` of the list that `nextX` gives |

**The domains.** `StateXOK` asks in places for every integer, as `forall x, quorum a x = true -> Priest x` of a
node, so no function of a state decides it. The text of a state names finitely many members: a subset is a mask,
whose bits `bits_within` of `Written.v` holds to the range, and a function on a range is its values. `Text.v`
therefore defines a Boolean on the text for each domain predicate, `inside_<Type>'`, with the lemma
`inside_<Type>_ok` that it decides the predicate on the value that the text stands for, and from these `inside'`
with

```coq
Theorem inside_ok : forall w, decides (StateXOK (read' w)) (inside' w).
```

`compare'` computes `inside'` on each state before anything else, and `agree_inside` of `Text.v` proves that each
state of a file that agrees satisfies `StateXOK`. Each of these theorems prints its assumptions, and Rocq must print
none. The text has no form for a subset inside a record that is no node, inside a message or inside a list;
`rust_gen` refuses such a cluster.

`state_same'` compares the node of each member by `Node_eqb`, written to stop at the first field that differs, and
each list that stands for a set by `alike`: place by place, and where that fails each list within the other.
`Text.v` proves that states it accepts have `NodeEq` nodes at each member and the same elements in each set. Where
`rocq/core.txt` declares `still computed`, `compare'` computes `stillX` of `Exec.v` on each state; elsewhere it holds
`fun _ => true` in that place.

`computed_once` closes both lemmas by one computation: it hands the kernel `eq_refl` under `vm_cast_no_check` as a
lemma of its own, so that `Qed` computes nothing more. Where the kernel refuses, it computes once more and fails
with `Rocq computes` and the value, as `Rocq computes (Differs 5 (Missing 0))`, or `(Agree 11 56)` where a file
states other counts.

**What Rocq cannot refuse.** A state written without one of its messages, with a message changed, or without an
element of a history is the text of another state, and where the written successors are the successors of that
state Rocq accepts the file. Nothing in a file says which states an exploration kept. The check program therefore
reads each file back from its text, each value built by the checked constructor of the core, and fails unless

- `init'` of `Start.v` is the first state of the cluster;
- each state of a file is one that the exploration kept, none stands twice, each kept state stands in a file, and
  each file holds as many states as are kept for it;
- the truth values written are those that the cluster gives;
- each written successor is one that `next` gives, none stands twice and none is lacking;
- each successor is a kept state, or, in a covering search, a state that a kept state covers, as `control` and
  `covers` of that search decide it on the successor that `next` gave;
- the lemma of each file and `states.txt` state the counts.

`scripts/rocq-cluster.sh` compiles the fixtures `states-paxos_single` and `states-still-computed` of
`conformance/fixtures/cluster` with the lemmas of the covering search. The first holds the first 300 of the 68,500
states that the covering search of single-decree Paxos keeps, as `rust_gen` and the check program wrote them,
twelve files `Planted_*.v` that Rocq must refuse, each with the verdict that `fixture.txt` names, among them a
state written outside a domain, and three files `Unseen_*.v` with a state that is none of the kept ones, which
Rocq accepts and the reader of the check program refuses. `scripts/plant-states.py` writes these fifteen files from
the files that the check program writes twelve states a file. The second holds the cluster of `counter` with a
`stillX` written by hand, and a state that is not `Still`; its `Text.v` is written by hand and decides no domain.

### The gate on the states of an exploration

`ultrastate_receipts gate --states <folder>` compares the states that an exploration kept, and
`scripts/rocq-gate.sh --states <folder>` writes `Text.v` first. The gate runs the check program as a job under its
caps: `--explorer <program>`, or else `cargo run --release --features explore -p <crate>` in the workspace of the
checkout, with the folder of the core's files and `states`. Before Rocq compiles a file it holds that

- the folder holds `Text.v`, `Start.v` and each `States_<k>.v` that `states.txt` counts, and no other Rocq file;
- the counts that the lemmas of the files state sum to the states and the successors of `states.txt`;
- the sweep reports as many states as kept: `kept` in the report of a covering search, `states` in that of an
  exploration in full;
- `states.txt` names no violated property.

Rocq then compiles each file as a job under the caps, and the gate states each lemma itself, in a file of its own
that Rocq compiles once the file it names is accepted:

```coq
#[local] Instance sizes_of_core : Constants := (mkConstants 3 1 1 false).
Definition compared :=
  UltraCluster.Compare.compare Proof.Text.read' Proof.Text.inside' Proof.Text.state_same'
    Proof.Exec.nextX Proof.Text.after' (fun _ => true)
    (fun x => UltraCluster.Compare.Truth (Proof.Exec.ConsistentX x)
                (UltraCluster.Compare.Truth (Proof.Exec.OutcomeChosenX x) (UltraCluster.Compare.Told))).

Lemma stated : Proof.Text.sizes' = sizes_of_core /\ Proof.Text.compare' = compared.
Lemma proved : Proof.Text.inside' Proof.Start.init'
  && Proof.Text.state_same' (Proof.Text.read' Proof.Start.init') Proof.Exec.initX = true.
Lemma proved : Proof.Text.compare' Proof.States_1.cases' = UltraCluster.Compare.Agree 5000 21567.
```

The sizes are those of the one instance of `rocq/core.txt`, the properties those of `rocq/proof.txt` that `Exec.v`
decides, in that order, and `Proof.Exec.stillX` stands for `(fun _ => true)` where `core.txt` declares `still
computed`. The first statement is that of `Text.v`, proved by `reflexivity`, and the gate requires `agree_means`,
`inside_ok` and `agree_inside` beside it. The other two are proved by `init_agrees` of `Start.v` and by
`states_agree` of a file, with the counts read from the text of that file: a lemma about other cases, or with
other counts, does not prove them. Each must rest on no axiom, or on those of `rocq-axioms.txt` alone.

The reading of a state, the check of its domains, the equality of two states and the successors that a change
stands for are those of `Text.v`, which `rust_gen` wrote, and what Rocq cannot refuse rests on the check program,
as above. A property that a kept state violates ends the run: `core.txt` has no line that declares one as to be
found violated.

`conformance/fixtures/states` holds the first 300 states of single-decree Paxos as the fixture `paxos_single`,
and eleven fixtures with one error each, which `gate --self-test` requires the gate to refuse: a file of states
left out or added, counts of `states.txt` or of the sweep that are not the sum of the lemmas, a violated property,
a lemma that states another count than Rocq computes, a lemma that is admitted or rests on an axiom, a lemma that
compares no state, and a `Text.v` that computes no property. A `fixture.txt` names the folder of `Spec.v` and
`Exec.v` with `spec`, a fixture below its own files with `base`, and a file of states elsewhere with `file`; the
folder `states` holds the files, `states.txt` and, as `sweep.txt`, the report of the sweep.

### The receipt of a cluster

`ultrastate_receipts gate --cluster <folder>` compares the cluster of a specification whose `rocq/core.txt` names
one, and `scripts/rocq-gate.sh` calls it once the core is accepted. The gate

1. does nothing where `rocq/cluster.receipt.md` is current: no exploration and no Rocq starts;
2. tries nothing while `rocq/core.receipt.md` is not current: the core is compared first;
3. tries the lemmas of the covering search, where `core.txt` declares one, as `gate --covering` does;
4. has the check program explore the cluster and Rocq compare the kept states, as `gate --states` does;
5. holds that the check program ran the search that `core.txt` declares, and that each lemma which `states.txt`
   names, for the conditions and for each covered property, is one that step 3 proved;
6. writes the receipt, unless a file that it names changed while Rocq ran.

The receipt lies beside that of the core. It names by SHA-256 `core.txt`, `proof.txt`, `out/Spec.v`, `out/Exec.v`
and each proof by hand in `rocq/cluster/hand/`; each file of `rocq/lib`, `rocq/step` and `rocq/cluster`; the
crate, with the hash that the receipt of the core names; `rocq-axioms.txt`; and `conformance/refused/cluster.txt`;
and it names the version of Rocq. Its other lines give the search, the sizes, the states kept and their files,
the successors compared, the report of the sweep without its time, the lemma of the conditions, and for each
property of `proof.txt` whether it was explored, covered by which lemma, or not covered; a property that
`Exec.v` does not decide is not explored. `ultrastate_receipts check` compares the receipt with the checkout as
it does that of a core, and `stale --targets cores` lists it: a changed crate makes both receipts stale, a changed
file of `rocq/cluster` or of `rocq/cluster/hand/` that of the cluster alone.

### The receipt of the program part

Where `core.txt` names a cluster and a restart event, `gate --cluster` then tries the restart of a node as
`gate --program` does, once `rocq/cluster.receipt.md` is current, and writes `rocq/program.receipt.md` when Rocq
proved `Restart_stored`, `Number_kept`, `Number_set` and `Restart_agrees`. A current receipt starts no Rocq. The
receipt gives the restart event, the fields that the node crate stores, the rows and fields of the table that its
tests hold the restart to, and the claims. It names by SHA-256 `core.txt`, `Spec.v` and
`Exec.v`; each file of `rocq/lib` and `rocq/step`; the crate of the core and the node crate; `rocq-axioms.txt`;
and `conformance/refused/rust.txt`, which lists the errors planted in a restart; and it names the version of
Rocq. `ultrastate_receipts check` holds it stale where one of these changed and while the receipt of the cluster
is not current, and `stale --targets cores` lists it.

## The rules of translation

`Spec.v` follows the specification by one rule for each construct.

| | TLA+ | Rocq |
|---|---|---|
| R1 | `CONSTANTS`; `ASSUME` | the fields of the class `Constants`; the proposition `Assumptions` |
| R2 | `a..b` as a set; `x \in a..b` | `zr a b`; `a <= x <= b` |
| R3 | `[f : S, ...]` | a record `Node` with the constructor `mkNode`, and `NodeOK` for the sets of its fields |
| R4 | a union of records told apart by `tag` | an inductive with one constructor for each tag, its fields in order; an event that is a message is `Ev<Tag>` |
| R5 | a function on a set, `f[x]`, `EXCEPT` | a function on `Z`, application, `upd` |
| R6 | a set as a state variable; `{}`, `\cup`, `\in`, `\subseteq` | a predicate; `False`, `\/`, application, `forall` |
| R7 | `<<>>`, `<<m>>`, `Range` | `[]`, `[m]`, `In` |
| R8 | `CASE` on a tag; `IF`, with `=`, `<`, `/\`, `~` in `Step` | `match`; `if`, with `=?`, `<?`, `&&`, `negb` |
| R9 | `Init`, `Next`, `x'` | predicates on a state and on two; `x' = e` for each element |
| R10 | `Spec => []P` | `P` holds on every `Reachable` state |
| R11 | a subset of a range as a field | a function to `bool` |
| R12 | `Cardinality`, majorities of such a field | `card`, `majb` |
| R13 | `[i \in 1..k \|-> e]` as a sequence | `map` over `zr 1 k` |
| R14 | `m.f` where `m` has the tag `T` | the argument of the constructor |
| R15 | `[S -> T]` as a field | as R5, with its sets in `NodeOK` |
| R16 | a sequence; `Len`, `Append`, `\o`, `s[i]`; `BSeq(S, n)` | a list; `len`, `++`, `elt d s i`, which is `d` outside the sequence; `len s <= n` and each element in `S` |
| R17 | a set of strings | an inductive with one constructor for each, and its equality |
| R18 | `CHOOSE x \in a..b : P(x)` | the first such `x`; right wherever at most one satisfies `P` |
| R19 | `{NoVote} \cup [...]` | one record, of which `NoVote` is a value |
| R20 | `=` of nodes | `NodeEq`: field by field, a function's values on its set |
| R21 | `\E q \in SUBSET S`; `A \in SUBSET S` | `SubsetOf S q`: each subset is one function; as `A \subseteq S` |
| R22 | a definition that the configuration replaces, `Ballot <-[Voting] MCBallot` | the replacement |
| R23 | an operator of an `INSTANCE` | its definition with the substitutions made |
| R24 | a function or a subset on a range `a..b`, as a field of a message | the list of its values: sent as `tabulate a b f`, read as `look d a l`, which is `d` outside the range; `is_table a b l`, and each value in its set |

`InitNode`, `Step` and the operators they use are programs over `Z`, `bool`, lists, records and inductives. Propositions begin
with the states of the cluster.

R20 and R21 are what makes the translation computable. A function of a node is defined on all integers in Rocq and on its set
alone in TLA+, so Rocq's `=` on nodes would tell apart what TLA+ does not.

R24 does the same for a message. The network is a set of messages, and whether a message is in it is Rocq's `=`. A message
therefore holds no function: it holds the values on the range, in order, and two such lists are equal where TLA+'s functions
are. A subset is the function to `bool`. `Spec.v` imports `Tables.v` where a message holds a table, and `Sequences.v` where the
text uses `len` or `elt`.

In `[f EXCEPT ![k] = v]`, where `f[k]` is itself a function that gives sets, `v` is read at the indices that the update leaves
out: `[votes EXCEPT ![p] = [n \in Number |-> {}]]`.

## What has no rule

`rocq_gen` stops at the first construct without a rule, names it with its module, line and column, and writes nothing. Without
a rule are:

- temporal formulas other than `Spec => []P`, a primed variable outside the updates of `Next`'s action, and a variable that the
  action leaves unassigned;
- a recursive definition, an operator that takes an operator, and each operator of the standard modules that the table above
  does not name, such as `Seq` without a bound and `STRING`;
- a function of more than one argument, a function or a subset on something else than integers, and `SUBSET S` where `S` is no
  range;
- a string outside a set of strings that a definition names;
- `CASE` without `OTHER`, unless it is on a tag with an arm for each, or has a guard `TRUE`;
- `CHOOSE` from another set than a range, and a quantifier without a set or over the parts of a tuple;
- a state variable that holds a set of functions or of sets;
- a field of a message that holds a function or a set inside another value, as `[S -> [S -> T]]`, `[S -> SUBSET T]` or
  `(SUBSET S) \X T`, on something else than a range, or whose values have no default (such as a string or a message);
- `@` in `[f EXCEPT ![k] = v]` where `f[k]` is a function that gives sets;
- `s[i]` of a sequence of strings, functions, sets, messages or events, or of records or tuples that hold one: they have no
  value to stand outside the sequence;
- `=` between values of two types, and between records, tuples or sequences that hold functions, other than nodes (R20);
- a union of records told apart by `tag` beside `Message` and the local events, and nodes whose identities are no `0..(k - 1)`;
- in a property of `proof.txt`: a quantifier over messages, tuples, the strings of a set or `BOOLEAN`. `Exec.v` decides a
  property by computation, and the invariant has no such limit.

## A single machine

A specification whose `InitNode` takes no parameter is a single machine: no network, no other nodes. `spec/` holds `Node`,
`Message`, `Event`, `InitNode` and `Step`; the module of `proof.txt` states the behaviour in one variable, in this form alone:

```tla
VARIABLE table
TypeOK == table \in Node
Init == table = InitNode
Next == \E e \in Event : table' = Step(table, e).node
```

`Event` is a union of record sets told apart by `tag`; a message that the machine receives is written there as an event.
`Spec.v` then has a `State` of that variable, the domain `EventOK` of the events, and

```coq
Definition Take (e : Event) (st st' : State) : Prop := table st' = node (Step (table st) e).
Definition Next (st st' : State) : Prop := exists e, EventOK e /\ Take e st st'.
```

Each property holds on every `Reachable` state: after every sequence of events. A step that changes nothing is a step too. A
property speaks of the state; what a step sends is in no state, so that the comparison of `Step` alone covers it. In `Exec.v`
the list `EventX` holds the events, `EventX_ok` proves that it holds all of them, and `nextX` gives one successor for each. A
kind of step in the lemmas is an event. `conformance/fixtures/rocq/timers` is an example.

## The executable form

`Exec.v` gives `Init`, `Next` and the properties once more, over states whose sets are lists, and proves for every size:

- `init_ok`: the initial state is the specification's, and its only one;
- `next_sound` and `next_complete`: the listed successors of a state are its successors under `Next`, and all of them;
- `<Property>_ok`: the Boolean function decides the property.

`Same` holds of two states of the specification with the same values and the same elements in each set, on the nodes
that there are. `Exec.v` proves that neither `Next` nor a property tells such states apart, and what an exploration of
`nextX` therefore says of `Next`, with `ReachableX` for the states that `nextX` reaches from `initX`:

- `Next_same`: `Same a b -> Next a a' -> exists b', Next b b' /\ Same a' b'`;
- `<Property>_same`: `Same a b -> <Property> a -> <Property> b`;
- `<Property>_explored`: a property whose function is true on every state of `ReachableX` holds on every state that
  `Next` reaches.

A property that reads a function of the state at an index that is no bound variable, as `nodes[nodes[p].heard]`, gets
neither of the last two and a comment in their place: `Same` compares the nodes of the cluster alone, and the index may
lie outside them. `rust_gen` refuses a cluster that decides such a property, and names it.

Where `rocq/core.txt` declares `still computed`, `Exec.v` of a cluster also holds `stillX`, which a covering search
computes on each state it stands on: whether every event offered there that neither changes its node nor sends a
message the network lacks leaves each history variable as it is. `stillX_ok` proves that such a state satisfies the
history conjuncts of `Take`, which is what `Still` states. `rocq_gen` refuses a single machine with that line, and a
history variable whose update it cannot decide.

`StateXOK` states the domain of each variable of `StateX` as one conjunction, in the order of `State`. The conjunct of a
variable `v` is `TypeOK_v` of the invariant, in `out/inv/TypeOK_v.v`, on the state that `den` gives, unfolded: `NodeOK`
for each node, `MessageOK` for each message of the network, and for a history the bounds of its elements, with its
length where it is a sequence. `rocq_gen` refuses a variable for which `TypeOK` has no conjunct `v \in S` or
`v \subseteq S`. The gate states that `StateXOK sx` equals the conjunction of the `TypeOK_v (den sx)` and proves it by
`reflexivity`, so that `Exec.v` states no domain narrower or wider than the invariant's.

A `proof.txt` without a line `invariant` asks for the translation alone: `rocq_gen` then writes `Spec.v` and `Exec.v`,
with `StateXOK` from the `TypeOK` of the module, and the cases, and no lemma. The gate compares the translation, and the
record says `compared, nothing is proved`.

## The comparison

`rocq_gen --cases <dir> <rocq folder>` writes cases into `<dir>`: Rocq files that state that `Exec.v` computes what `tla-rs`
computes from the TLA+ at each configuration of `proof.txt`. As `Exec.v` is proved to compute what `Spec.v` states, the cases
tie `Spec.v` to the TLA+. Each file defines its helpers, whose names end in `'`, imports `Spec` and `Exec`, gives the constants
of one configuration as an instance of `Constants`, and proves `all_cases = true` by `vm_compute`. Where a case disagrees, the
proof fails with the place of each such case: its list and its number in the list.

| File | Cases |
|---|---|
| `<Config>_start.v` | `InitNode` of each node; `Node_eqb` of nodes and of copies with one field changed; `initX`; `AssumptionsX` |
| `<Config>_steps_<n>.v` | `Step` on a node and an event: the next node and the messages sent |
| `<Config>_states_<n>.v` | `nextX` of a state: the same set of successors, each written as what changed; each property |

A file holds at most 5,000 cases, in lists of 100, and names each node once. `Step` is compared on every pair of a node and
an event up to 40,000 pairs, and on a seeded sample of them beyond. The states are 2,000 at most: reachable ones, and copies
with one field, message or history entry changed within its type, which show properties false. `cases.txt` names the files
written, which the next run removes. A single machine has one `InitNode`, and `nextX` one successor for each event. The command
prints the number of cases of each kind for each configuration.

It refuses to write cases that tell too little: an arm of `Step` or an action of `Next` never taken or never left untaken, a
property never true or never false, a constant that has one value at all configurations, assumptions that hold at none. It
names each conjunct of a property that no case shows false by itself, without refusing.

## Proving

```sh
rocq_gen examples/paxos/paxos_single/rocq                # after a change of the specification or the invariant
scripts/rocq-gate.sh examples/paxos/paxos_single         # proves what the record does not know, and records it
scripts/rocq-gate.sh examples/paxos/paxos_single --only L_LedgerInv_1_Forget
```

[The Rocq gate](../docs/ultrastate_receipts.md#the-rocq-gate) describes the outcomes. What Rocq printed on
a file that was not accepted lies in `target/rocq/<folder>/outputs/`.

To prove a lemma by hand, copy its last attempt from `out/attempt<n>/` to `hand/`, keep the name and the
statement, and replace the proof. The file in `hand/` takes the place of the attempts, and `rocq_gen` leaves
it alone. The gate states each lemma itself: a file whose lemma says less than its name asks for is
refused.

## A specification written in Rocq

A folder whose `proof.txt` holds `source rocq` has no TLA+ specification. `Spec.v` defines the class
`Constants`, `Assumptions`, `State`, `Init`, `Next` and each property; `Safety.v` proves `<Property>_safe` for
each, and `Witness.v` proves `witness`: some constants satisfy `Assumptions`, and a state other than an
initial one is reachable. Lemmas in `hand/` have statements of their own. Nothing ties such a
specification to another text, and its record says so. `conformance/fixtures/rocq/lease` is an example.

### An executable form written by hand

Such a folder may hold an `Exec.v` beside `Spec.v`, written by hand: `Init`, `Next` and the properties once more, over
states whose sets are lists. [`conformance/fixtures/rocq/lease/rocq/Exec.v`](../conformance/fixtures/rocq/lease/rocq/Exec.v)
is the example, a single machine with a set of grants. The file has this form:

1. It lies beside `Spec.v` in `rocq/`, imports `Spec`, and defines nothing under a name of `Spec.v` or of `rocq/lib`.
2. The names are fixed: the record `StateX` with the constructor `mkStateX` and a field `<v>X` for each variable `<v>`
   of `State`, in its order; `den`; `Same`; `StateXOK`; `EventX`; `initX`; `takeX`; `nextX`; `<Property>X` for each
   property of `proof.txt`; the theorems `init_ok`, `next_sound`, `next_complete`, `<Property>_ok`, `Next_same`,
   `<Property>_same` and `<Property>_explored`.
3. A variable that is a value keeps its type in `StateX`. A set `T -> Prop` becomes `list T`, where `Spec.v` gives `T`
   a domain `<T>OK`.
4. `den` is `mkState` applied to `<v>X sx` for a value and to `fun y => In y (<v>X sx)` for a set.
5. `Same` is a conjunction in the order of `State`: `<v> a = <v> b` for a value, `forall y, <v> a y <-> <v> b y` for a
   set.
6. `StateXOK` has one conjunct for each variable: `NodeOK (<v>X sx)` for the node, `forall y, In y (<v>X sx) -> <T>OK y`
   for a set.
7. `EventX` lists the constructors of `Event` in their order, each as `flat_map (fun a1 => … [K a1 …]) <range>` with
   the ranges `zr lo hi` or `members n`, joined by `++`.
8. `takeX` is `let r := Step (<node>X sx) e in mkStateX (node r) H1 … Hk`, each `Hi` a term over `e`, `r` and `sx`.
   `nextX` is `map (fun e => takeX e sx) EventX`.
9. The term of a set is its list, `l ++ out r`, `l ++ [x]` or `filter (fun y => b) l`, under `if` and `match e with`.
10. `<Property>X` gives a `bool` from `&&`, `||`, `negb`, comparisons, and `forallb` and `existsb` over `zr`, `members`
    or a list of the state. A quantifier over a whole type or over `Z` is restated over a list or a range, and
    `<Property>_ok` proves the restatement.
11. The definitions lie in a section with `Context {C : Constants}`.

The gate decides the file as one claim, the executable form, and records it after the theorem. It trusts no statement
of the file. It has Rocq print the record `State`, takes the variables from what Rocq prints, and writes each statement
itself, for every value of the constants. A statement names `Init`, `Next`, the properties and the variables in full,
as `Proof.Spec.Next`, and the gate's file imports neither `Spec` nor `Exec`:

| Statement | Proved by |
|---|---|
| `Init (den initX) /\ forall st, Init st -> Same st (den initX)` | `init_ok` |
| `In y (nextX sx) -> Next (den sx) (den y)` | `next_sound` |
| `Next (den sx) st -> exists y, In y (nextX sx) /\ Same st (den y)` | `next_complete` |
| `decides (<Property> (den sx)) (<Property>X sx)` | `<Property>_ok` |
| `<v> (den sx) = <v>X sx` for a value, `<v> (den sx) y <-> In y (<v>X sx)` for a set | computation |
| `Same a b -> <v> a = <v> b` for a value, `Same a b -> forall y, <v> a y <-> <v> b y` for a set | the conjunct of `Same` |
| `Same a b -> Next a a' -> exists b', Next b b' /\ Same a' b'` | `Next_same` |
| `Same a b -> <Property> a -> <Property> b` | `<Property>_same` |
| `(forall sx, ReachableX sx -> <Property>X sx = true) -> forall st, Reachable Init Next st -> <Property> st` | `<Property>_explored` |

`ReachableX sx` stands written out, as `Reachable (fun x => x = initX) (fun x y => In y (nextX x)) sx`. With the last
statement, a property that holds on every state a program reaches by `nextX` holds on every state the specification
reaches.

The gate records the claim when Rocq accepts every statement closed, or resting on listed axioms alone. It states
nothing about `NodeEq`, `Message_eqb` or `AssumptionsX`, which such a file need not define. Its statements hold a file
to rules 2, 4 and 5 as far as they name a definition; the gate does not check rules 6 to 10. It refuses:

- a theorem about a definition that `Exec.v` gives under a name of `Spec.v`, as a `Next` of its own without an event:
  the statement speaks of `Proof.Spec.Next`;
- a `Same` without the conjunct of a variable, as `Same does not compare the variable server`;
- a theorem that says less than the statement, as a `next_complete` about the listed events alone;
- a proof that rests on an admitted lemma, as one about an `EventX` that leaves out an event: the claim is open;
- a `State` that Rocq prints as no record, with a parameter or without a variable, and a variable that is neither a
  value nor a set, as a function to a node.

`conformance/refused/rocq.txt` lists the first four, each planted in the `Exec.v` of a folder
`conformance/fixtures/rocq/hand-<error>`, and the gate's self-test refuses each. A folder without `Exec.v` is proved as
before and its record holds no such claim. `scripts/rocq-gate.sh <folder> --only executable` decides the claim alone.

## The Rust core

`rust_gen <rocq folder>` writes the Rust core of a specification: a crate, `no_std` and without `unsafe`, with the
types, `init_node` and `step`. It reads `Spec.v`, or `out/Spec.v`, as Rocq prints it: `InitNode`, `Step`, the types,
the domain predicates and every definition these name. It reads no source text, so notation, implicit arguments,
coercions and abbreviations are Rocq's work, and a `Spec.v` written by hand reads as a translated one does. The gate
then has Rocq compare the core with `Step`; [Why the proof holds for the Rust](../docs/PROOF_TRANSFER.md) says what
that shows.

[`conformance/fixtures/rocq/lease/rocq/Spec.v`](../conformance/fixtures/rocq/lease/rocq/Spec.v) is the example of
this section: a server that grants one client at a time a lease with a deadline.

### The shape of `Spec.v`

`rust_gen` finds each part by its name, and refuses a `Spec.v` that lacks one with that name, as
``the specification defines no record `Node` ``.

| Name | Must be | In `lease` |
|---|---|---|
| `Constants` | a class whose fields are of `Z` or `bool` | `Class Constants := mkConstants { Clients : Z; Duration : Z; Drift : Z; MaxTime : Z }` |
| `Node` | a record | `Record Node := mkNode { now : Z; holder : Z; deadline : Z }` |
| `Event` | an inductive with one constructor for each kind of event | `Tick (time : Z)`, `Acquire (client : Z)`, `Release (client : Z)` |
| `NodeOut` | a record of exactly `node : Node` and `out : list T`, with `T` a record or an inductive | `Record NodeOut := mkOut { node : Node; out : list Grant }` |
| `NodeOK` | a conjunction that gives each field of `Node` its domain | `0 <= now s <= MaxTime /\ (Client (holder s) \/ holder s = Nil) /\ 0 <= deadline s <= MaxTime + Duration` |
| `EventOK` | a `match` on the event that gives each argument of each constructor its domain; or `LocalEventOK` with `MessageOK`, where an event may be the arrival of a message and `LocalEventOK` is `False` for it | `Tick t => 0 <= t <= MaxTime`, `Acquire c => Client c`, `Release c => Client c` |
| `<T>OK` | the domain of an output, for the `T` of `out`; not needed where `T` is `Node` | `GrantOK` |
| `InitNode` | a node; it takes nothing, or the node's name as one `Z` | `Definition InitNode : Node := mkNode 0 Nil 0` |
| `Step` | a function of the node and the event, whose body is a `match` on the event | `Definition Step (s : Node) (e : Event) : NodeOut := match e with ...` |
| `Assumptions` | a proposition about the constants, which every lemma about `Step` assumes and which must compute to true at the sizes of the core | `0 < Clients /\ 0 < Duration /\ 0 <= Drift /\ 0 <= MaxTime` |

In `lease` the definitions lie in a section with `Context {C : Constants}`, and take the constants as an implicit
first argument where they use one. A further parameter of `Step` beside the node and the event is refused as
``the parameter `x` is one too many``, and a third field of `NodeOut` as ``the field `x` is one too many``.

### The domains

Each conjunct of a predicate is the domain of one field, or of one argument of a constructor, in one of these forms.
A bound is an expression in the constants, and a predicate that `Spec.v` defines by another name, as `Client c` in
`lease`, is unfolded first.

| Conjunct | Domain |
|---|---|
| `lo <= f <= hi`, also with `<`, and with `\/ f = c` | a range of integers, and one value more that stands for none |
| `Member n f` | `0..n-1` |
| `SubsetOf (members n) f`, `SubsetOf (zr lo hi) f` | a set over a range, as a function to `bool` |
| `forall x, lo <= x <= hi -> D (f x)`, `forall x, Member n x -> D (f x)` | a function on a range, with `D` the domain of its values |
| `forall x, f x = true -> lo <= x <= hi` | a set over a range |
| `len f <= n` with `forall x, In x f -> D x` | a sequence of at most `n` elements |
| `is_table a b l` with `forall x, In x l -> D x` | a table: the values of a function on `a..b` |
| `flag a = true -> D` with `flag a = false -> a = c`, for a field `flag : bool` of a record | a record that may be absent, and is `c` then |
| the predicate of another record or inductive | that type's domain |
| `True`; `False` for an arrival in `LocalEventOK` | no bound; no local event |

A field of `bool` or of an inductive without arguments needs no conjunct. Another field without one is refused as
``the field `x` has no domain: the type is unsized``, a field with two as `` `x` of `T` has two domains``, and a
conjunct of another form as ``the conjunct `...` has no rule``: the generator cannot size that field.

### What has a Rust counterpart

| Rocq | Rust |
|---|---|
| a record | a struct whose fields are private to the crate, with `try_new`, which gives `None` for a value outside its domain, and a getter for each field |
| an inductive without arguments | an enum |
| an inductive with arguments | a struct around an enum with fields, with a constructor for each case that gives `None` outside the domain |
| `Z` with a domain | `Int`, one integer type for the crate, the narrowest that holds every domain |
| `Z -> T` on `0..n-1` | `[T; n]` |
| `Z -> bool` on `0..n-1` | `Set`, a bit set of at most 64 members |
| `Z -> Z -> bool` | an array of bit sets |
| `list T` of bounded length | a struct of a fixed array and a length; `out` of at most one output is an `Option<T>` |
| `match`, `if`, `let`, a call of a definition | `match`, `if`, `let`, a call of a function |
| `fun x => ...` given to a library function, as the value of a set or a function, or bound by `let` | a function with one `while` loop over the constant domain |
| a definition that takes a function or a set | a function that takes an array or a bit set |
| the functions below | a helper or a loop, written once in the generator |

The functions with a counterpart are `andb`, `orb`, `negb`, `Bool.eqb`; `Z.add`, `Z.sub`, `Z.div`, `Z.modulo`,
`Z.eqb`, `Z.leb`, `Z.ltb`; `nil`, `cons`, `app`, `map`, `filter`, `forallb`, `existsb`, `flat_map`; and of `lib/`:
`upd`, `zr`, `choose`, `members`, `card`, `majb`, `subsetb`, `len`, `elt`, `nilb`, `tabulate`, `look`. None is read
from its definition. The Rust of each is compared with the Rocq function on 909 cases beside every core (916 when a core uses `Set` helpers).

The Rust returns Rocq's value where a specification never goes: `a / 0 = 0` and `a mod 0 = a`, `choose` without a
match is 0, and `elt` and `look` outside their range give their default. The outputs of an arm are written as `[]`,
`[m]`, `l ++ l'` or `map f (zr a b)`, from which their greatest number follows. A numeral or a constant past `i32`
is refused.

### What is refused

`rust_gen` stops at the first form without a counterpart, names the definition that holds it, and writes nothing.

| In `Spec.v` | Refused as |
|---|---|
| `nat`, `option`, `prod`, a string as a type | ``the type `nat` has no Rust counterpart`` |
| a type with parameters; a `CoInductive`; a recursive type; a type that is no `Set` | `a type with parameters has no Rust counterpart`, and alike |
| a `Fixpoint`, or a `fix` inside a definition | `` `fix` has no Rust counterpart`` |
| an axiom or a `Parameter` | ``an axiom or a `Parameter` has no Rust counterpart`` |
| a definition closed with `Qed` | `an opaque definition has no Rust counterpart` |
| a `Program Definition`, whose term holds `proj1_sig`; a `sumbool` such as `Z.eq_dec`; a function outside the list above, such as `Z.max` | `` `Stdlib.ZArith.BinInt.Z.max` has no Rust counterpart`` |
| a dependent `match`, which prints with `as` | ``a `match` with `as` has no Rust counterpart`` |
| a `fun` or a `match` applied to an argument | ``an applied `fun` has no Rust counterpart`` |
| a proposition inside `Step` | `a proposition has no Rust counterpart` |
| a numeral past 64 bits | `a numeral past 64 bits has no Rust counterpart` |
| a term that Rocq cuts at its printing depth | ``the term is cut to `...` `` |

A nested pattern needs no rule, because Rocq prints it as nested matches.

### Three forms of a section

A `Spec.v` written by hand may use these in its section, and each has a rule:

- A **`Let`** prints as a `let` at the head of a definition that uses it, and is read as a local definition.
- A **type ascription**, `(t : T)`, prints as a cast, and the reader drops the type.
- A **`Variable`** prints as one more parameter of `Step`, which the shape refuses, as
  ``Step: the parameter `bias` is one too many``. State it as a field of `Constants`.

### Writing and comparing a core

`rocq/core.txt` names the crate and the sizes, one instance of `Constants`:

```
crate lease_core
instance mkConstants 2 10 3 100
```

The core's receipt and `scripts/rocq_sizes.py` are about the first line `instance`, the sizes of the committed
crate. The list of a core passes over the lines of a cluster: `cluster`, `set`, `search`, `covered`, `still` and
`restart`. The gate does not compare a core whose `core.txt` holds a second line `instance`.

```sh
rust_gen <folder>/rocq              # writes the crate <folder>/out/<crate>
rust_gen --check <folder>/rocq      # fails where the crate is not what rust_gen writes, and names the first file
scripts/rocq-gate.sh <folder>       # proves the specification, compares the core, writes rocq/core.receipt.md
```

`rust_gen` and the gate need Rocq at the version of `rocq-version` in the `PATH`. `rust_gen` proves nothing: it
refuses sizes at which Rocq does not compute that `Assumptions` hold, and a core in which an arm of `step` reads
other fields than the lemma `Step_reads_<Arm>` names, and the gate has Rocq decide that lemma with the others. A lemma that the generated script does not prove may be proved by hand
in `rocq/core/hand/<File>.v`; the statement stays the generated one.

The core of `lease` is committed: [`core.txt`](../conformance/fixtures/rocq/lease/rocq/core.txt) names the crate
[`lease_core`](../conformance/fixtures/rocq/lease/out/lease_core) and the sizes above, and its
[receipt](../conformance/fixtures/rocq/lease/rocq/core.receipt.md) counts 88,590 cases and 18 lemmas. Its `Int` is
`i8`, and its `out` is an `Option<Grant>`.
