# tla_generator Specification

## Purpose
The Rust crates that `ultrastate_codegen` generates from a specification: their safety, sizing, layout and
provenance, and how the committed output is kept equal to a fresh generation.
## Requirements
### Requirement: A generated crate is safe by construction
A crate generated from a `TLA-core` spec SHALL:
- be `#![no_std]` and allocate nothing;
- carry `#![forbid(unsafe_code)]`;
- deny `clippy::indexing_slicing`, `clippy::as_conversions` and `clippy::cast_possible_truncation`;
- contain no `panic!`, `unwrap`, `expect`, `unreachable!` or `todo!`;
- pass clippy under the workspace's lints with warnings denied;
- build for a bare-metal target (`thumbv7em-none-eabihf`).

The released object SHALL hold no path to a panic: no reference to `core::panicking`,
`panic_bounds_check` or a `*_fail` helper. A deliberate fixture, an array indexed by a plain
integer, SHALL be refused by that check.

#### Scenario: The Synod priest's crate
- **WHEN** `paxos_single` is generated and built
- **THEN** it passes clippy with `-D warnings`, builds for `thumbv7em-none-eabihf`, and its release object references no panic helper

#### Scenario: The panic check refuses its fixture
- **WHEN** the panic check runs on the fixture that indexes an array by a plain integer
- **THEN** it fails and names the panic helper the object references

### Requirement: Types and arithmetic sized from the domains
The generator SHALL size each type from the spec's domains:
- **integers:** stored in the narrowest signed type that holds the model's integer domains, and
  computed in a type wide enough for every intermediate by interval arithmetic over the domains;
- **sets:** over a domain of at most 64 values, a bitset; a set of messages or of another union
  of tagged records, a bitset struct over that finite domain of at most 2^20 values, numbered by
  the union's index; a set of tuples of integer ranges, a bitset struct over at most 65,536
  values, numbered in mixed radix. `{e : x \in S}` with one bound is a fold over `S` that
  inserts `e` for each `x`, into the bitset struct the context expects or into a bitset of
  integers; `S` may be written in parentheses. The bitset of integers, `Set`, is wide enough for
  every set the core builds, stored or not, whatever the order of the calls: the values a set may
  hold are followed through literals, set maps, set operations, `IF`, `LET`, operators, records,
  functions and sequences. The generator refuses a set that may hold an integer outside 0..63,
  naming its range and location. A bitset struct leaves out an element outside its domain. The
  generator admits a set that may lack an element so only where the step stores, sends or does
  not read it, or joins it to another such set: the obligations prove that the step's result
  holds no such element, and the type invariant that the histories do not. It refuses such a set,
  or a value holding one, in a comparison, a membership test, `Cardinality`, `\subseteq`, `\cap`
  and `\`, naming the operation and the operand's location;
- **the union's index:** a union's variants follow each other in declaration order, and a
  variant is a mixed-radix number over its fields, the last the lowest digit, each field by a
  dense index of its type computed from the typer's exact cardinalities: an integer by its
  offset among its domain's values, a Boolean as 0 or 1, a set over `k` integers as its `k`-bit
  mask, `[D -> T]` as `|D|` digits of base `|T|`, `BSeq(S, n)` by its length's offset and then
  base `|S|`, a record by its fields, a sentinel record as the last value. `index` gives `None`
  for a value outside the union. An index numbers neither a union of more than 2^20 values, nor one
  with a field that holds a tagged union or a set of other than integers, itself or inside a
  function, a sequence or a record. Where the crate holds a cluster or a set of the union's
  values, the generator refuses such a union: naming the union, its definition's location and the
  count, or that it exceeds 2^127; or naming the union, the variant's tag, the field and its
  location. Elsewhere it generates the crate without `Message`'s index, and the crate's
  documentation says so and why. `index` and `from_index` allocate nothing and do not panic; a
  fallback only a generator bug reaches carries a `debug_assert!`. The index's private methods
  take no name a constructor of the union has;
- **domains:** a constant named after the domain lists its values. A domain of more than 65,536
  values without a gap is an inclusive range instead, in its constant and where the code iterates
  over it. `LOCAL_EVENT` lists the local events; a crate without a cluster leaves it out past
  65,536 values, and its documentation says so;
- **functions:** over a domain of at most 65,536 values, a fixed array. The generator refuses a
  function over a larger one, naming its location;
- **sequences:** of capacity `n`, an array of `n` elements with a length, whose slots past the
  length hold one fixed value, so equality, order and hash see the items alone; the outbox is
  such a sequence when `NodeOut` declares it, and an `Option` otherwise. An element may be a
  function or a sequence. Sequence types of one capacity whose elements have one Rust type share
  one struct, so a value moves between their fields. It holds the sequences over the join of
  their element sets, whichever is met first: the union of two sets of integers or Booleans, the
  subsets of the union of two sets' domains, and the functions and sequences over the join of
  their items. The generator refuses two sequence types whose structs take one name and whose
  elements differ in Rust type. A sequence's items hold at most 65,535 scalar values (integers,
  Booleans, sets and enumeration values, counted through records, arrays and nested
  sequences), so its length fits a `u16`; the generator refuses a larger one and names the
  count. A sequence literal of two or more elements takes the sequence type its context
  expects; an `IF` branch or `CASE` arm the context leaves untyped takes the type the other
  branches fix. The generator refuses such a literal where neither fixes a type, naming the
  definition it stands in;
- **a domain with a sentinel:** an `Option` or the sentinel constant.

`%` SHALL print as `rem_euclid`.
Reads, item updates and narrowings that the obligations prove in range SHALL go through helpers
whose fallback only a generator bug can reach, with a `debug_assert!` on that fallback.
An operator SHALL be printed as one function per distinct combination of argument types
(integer ranges, set domains, sequence types) and expected result type among its calls; an
instance whose code equals an earlier one's calls that function. An integer parameter takes the
hull of its argument's range and the model's integers, or, when the body is not translated over
that hull, its argument's range alone. Function names SHALL depend on
the source alone, and no local, a constructor's parameters and the bindings of the index among
them, SHALL take the name of a function it would hide. A local the printer adds, as a fold's
accumulator, SHALL take no name that a variable of the specification in scope has. The generator
SHALL print a helper only where the code calls it; a comment or a string literal calls none.
A `LET` definition without parameters SHALL be computed once before the first of these that uses
it twice or more and may compute it: its `IN` body, then each branch of an `IF` or `CASE` in that
body, from the outside in. A body or branch may compute it when one use is evaluated whenever the
body or branch is, when the condition that led to the branch evaluated it, or when no fallback can
run in it: when it is made of reads, literals, comparisons, sums, products, connectives, set
operations, `IF`s, the empty sequence and calls of definitions made of those. A definition that
one other definition computed once reads once, and nothing else reads, SHALL be printed in that
definition's value, and one computed nowhere at each use. A `LET`
definition with parameters that the printed body calls twice or more SHALL be a closure defined
before the body, whose parameters take the types its arguments join; it is inlined when called
once, or when calls expect different result types.
A value of one union where another is expected SHALL become a value of the expected union: a
local a `match` bound to one variant becomes the expected union's variant of that tag, built from
the field bindings; a union whose variants all belong to the expected one converts through
`From`; a union that holds all the expected one's variants narrows through a function whose
fallback T3 leaves unreachable. The generator SHALL refuse a matched tag the expected union lacks
or holds with other fields, and two unions neither of which holds the other's variants.

#### Scenario: A value only one branch may compute
- **WHEN** a `LET` definition is a `CHOOSE` that has a witness only where an `IF`'s condition holds,
  and its `THEN` uses the definition twice
- **THEN** the `THEN` computes it once, the `ELSE` never does, and the step agrees with `tla-rs` with
  debug assertions on

#### Scenario: An event forwarded as a message
- **WHEN** an arm whose `e.tag` is a message tag sends `e`, directly or through an operator
- **THEN** the crate compiles and sends the message of `e`'s tag, and an event of a tag `Message` lacks is refused

#### Scenario: A sequence past the size limit
- **WHEN** a node declares `BSeq(BSeq(0..1, 300), 300)`
- **THEN** the generator refuses it, naming the capacity and the 90,300 scalar values

#### Scenario: Messages of other than integers
- **WHEN** the messages carry a Boolean, a set, a function, a set of strings, a record with a
  sentinel and sequences
- **THEN** `from_index` gives a value at every position below `COUNT`, and `index` gives each
  value's position back

#### Scenario: Sequences that share a struct
- **WHEN** a node holds `BSeq(0..1, 2)` and a message `BSeq(0..2, 2)`, in either order
- **THEN** both are an `IntSeq2`, `from_index` gives a value at every position below `COUNT`, and
  `Node::try_new` returns `None` for a sequence that holds 2, which the message's constructor
  admits

#### Scenario: A union past the index's limit
- **WHEN** a cluster, or a node whose state holds a set of messages, has a `Message` of more than
  2^20 values, be it 2^20 + 1 or more than 2^127
- **THEN** the generator refuses it, naming `Message`, its location and the count, and one of
  2^20 values is generated

#### Scenario: A node past the index's limit
- **WHEN** a node without a cluster or a set of messages has a `Message` of more than 2^20 values
- **THEN** the crate compiles without `COUNT`, `index` and `from_index`, and its documentation names
  the count

#### Scenario: The Synod priest with 100,001 ballots
- **WHEN** the Synod priest is generated without its cluster for ballots 0–100,000 and takes the steps
  of ballot 99,999
- **THEN** `BALLOT` is the range 0–100,000, the crate leaves out `LOCAL_EVENT`, and each state and
  message equals `tla-rs`'s

#### Scenario: Integers stored as i32
- **WHEN** a model's integers need `i32`, so that `Int` is `i32` itself
- **THEN** the crate passes clippy under the workspace's lints: it expects the conversions from `Int` to
  `i32` that then change nothing

#### Scenario: A domain at the listing limit
- **WHEN** a domain has 65,536 values, or one more, with and without a gap
- **THEN** the constant is a range only for more than 65,536 values without a gap

#### Scenario: A message that holds a union
- **WHEN** a field of `Message` holds a tagged union or `SUBSET (Id \X Id)`
- **THEN** the generator refuses it where a set holds messages, naming `Message`, the variant's tag,
  the field and its location, and elsewhere leaves out the index, naming the same

#### Scenario: Tags and fields that print as the index's names
- **WHEN** `Message` has the tags `A` and `IndexA`, and a field named `set_index` or `valid`
- **THEN** the crate compiles without a warning, the constructors are `a` and `index_a`, and each
  constructor stores every field it is given

#### Scenario: A set map into a history
- **WHEN** a cluster adds `{<<p, k, new.log[k]>> : k \in a..b}` to a history of tuples
- **THEN** the set map is a fold over `a..b` that inserts each tuple into the history's bitset
  struct

#### Scenario: A variable named as the printer's accumulator
- **WHEN** a set map's body reads a `LET` definition or a bound variable named `acc`
- **THEN** the fold's accumulator takes another name, and `step` agrees with `Step`

#### Scenario: A set wider than every field
- **WHEN** a node's sets are subsets of 0..2 and an arm tests `8 \in {y + 1 : y \in {x + 5 : x \in s.acc}}`,
  directly, through a `LET`, or through an operator another call applies to `s.acc` first
- **THEN** `Set` is a `u16`, and the test is true where `s.acc` holds 2

#### Scenario: A set that lacks an element compared
- **WHEN** an arm compares `s.h`, a subset of `(0..2) \X (0..2)`, with `{<<x, x + 1>> : x \in s.acc}`
- **THEN** the generator refuses it at the set map, and generates the arm that stores the set map
  in `h`

#### Scenario: A replaced BSeq
- **WHEN** the configuration replaces `BSeq`
- **THEN** the generator refuses the first type that calls it, naming the location and the
  configuration's replacement

#### Scenario: An integer parameter put in a set
- **WHEN** an operator returns `{i}` for a parameter `i` called with node identities, in a model
  whose integers reach -1
- **THEN** the operator is printed for the identities, and its set is a bitset

#### Scenario: Synod sizes
- **WHEN** the Synod priest is generated with 3 priests, ballots 0–1 and decrees 0–1
- **THEN** `Int` is `i8`, sets of priests are `u8`, and `Node` takes at most 19 bytes

#### Scenario: Printing matches the source semantics
- **WHEN** the printer's tests evaluate each arithmetic and comparison construct over every value of its operand domains up to 16 bits, in the dev and release profiles
- **THEN** each printed result equals `tla-rs`'s evaluation of the source construct

### Requirement: Private state
Generated structs SHALL have private fields, each read through a documented `#[must_use]` getter.
Integer getters SHALL return the compute type. Outside the crate, values SHALL be created only by
`init_node`, `step`, the generated constants and the checked constructors: each record struct's
`try_new`, which takes its fields in the specification's order, integers as `i32`, and returns
`None` when a field lies outside its set unless the record is the type's sentinel record; each
bitset struct's `try_from_elements`, which returns `None` for an element outside the set's
domain; and each sequence struct's `try_from_items`, which returns `None` for more items than its
capacity or an item outside the join of the element sets that share the struct; and each union's
constructor per variant, named after its tag in snake case, which takes the variant's fields in
the specification's order,
integers as `i32`, and returns `None` when a field lies outside its set, or returns the value
when the variant has no fields. A record's `try_new`, a union's constructor and the
`try_from_items` of a sequence of sequences SHALL check each sequence they take, also inside a
function, against their own field's element set when the sequence's struct holds more, and print
no such check otherwise. A union SHALL be a struct over the enum of its variants, named
`<Union>Case`, in a field private to the crate; its `case` returns that enum, and its `Debug`
prints the variant. The constructors are `#[must_use]`, allocate nothing and cannot panic; no
public constructor is unchecked.

#### Scenario: No field assignment from outside
- **WHEN** a crate outside the generated one assigns `node.prev_bal`
- **THEN** it fails to compile

#### Scenario: A checked constructor refuses a value outside the type
- **WHEN** a crate outside the generated one calls `VoteSlot::try_new(true, 2, 0)`, whose `bal`
  lies outside `OptBallot`, or `VoteSlot::try_new(false, 0, 0)`, whose `got` is FALSE in a record
  other than `NoVote`
- **THEN** it gets `None`, and `VoteSlot::try_new(false, -1, -1)` gets `NoVote`

#### Scenario: A union refuses a variant outside the type
- **WHEN** a crate outside the generated one calls `Message::success(100, 100)`, whose fields lie
  outside `Priest` and `Decree`, or writes `Message(MessageCase::Success { to: 100, d: 100 })`
- **THEN** the call gets `None` and the expression fails to compile, so neither `step` nor
  `NodeOut::try_new` can be handed a message outside `Message`

### Requirement: Layout
By default the generator SHALL write one `src/lib.rs`. With `--multiple_out_files` it SHALL write
one module per type and per step arm, and the cluster, when the root module is one, to
`src/cluster/`: its state, one module per type and one per `impl` block. In that layout `src/lib.rs` re-exports the public items,
and each file imports exactly what it uses. With `--folder_out_name=<name>` it SHALL write the
crate to `<out>/<name>/` and name the package `<name>`; the name SHALL match `[a-z][a-z0-9_]*`.
The code it writes SHALL NOT depend on whether it checked the obligations.

#### Scenario: A core named as a module of its check crate
- **WHEN** the generator runs with `--check_crate --folder_out_name=message` on a cluster
- **THEN** `message_check`, which has a module `message`, builds and its checks pass

#### Scenario: One module per type
- **WHEN** the generator runs with `--multiple_out_files --folder_out_name=paxos_single`
- **THEN** `out/paxos_single/` holds a package named `paxos_single` with `src/types/`, `src/step/`, `src/constants.rs`, `src/operators.rs` and `src/utils.rs`, and the crate's public API equals the single-file layout's

#### Scenario: The check crate beside the core
- **WHEN** the generator runs with `--check_crate` on a cluster
- **THEN** it also writes the `std` package `<name>_check` to `<out>/<name>_check/`, with the same headers: α of each type and its inverse, every value of each type of at most 2¹⁶ values it can build, the cluster as an `ultrastate_sweep` model, the binary `<name>_check`, whose modes `plain`, `steps` and `edges` explore, check step agreement and compare successor sets, and whose modes `obligation_steps` and `alpha` check step agreement on the obligations' pairs and check α without exploring, and tests under `tests/` that run `alpha`, `obligation_steps`, and `steps` and `edges` on an exploration bounded at 1,000 states and, built with `--release`, on the complete exploration; on a root module that is not a cluster it writes nothing and says so

#### Scenario: A long check of the obligations' pairs
- **WHEN** the generator runs with `--check_crate`
- **THEN** the check crate's test that runs `obligation_steps` is ignored by default, its reason names the mode, and the mode itself still checks every pair

#### Scenario: The same code without the obligations
- **WHEN** the generator runs on one model with and without `--skip_obligations`
- **THEN** the code below every header is the same

### Requirement: Deterministic output with provenance
Each generated file SHALL open with the repository's license header and a header that states:
- generated code, not to be edited;
- the UTC time it was written;
- the generator's version;
- the `tla-rs` commit;
- the source spec as a path from the repository's root;
- the SHA-256 of the files the generator read, the spec's modules and the model's
  configuration, by name and content;
- the last commit that changed one of those files, for information;
- the model's constants;
- whether the obligations were checked, and their budget of evaluations a check;
- the command that generated it, with paths from the repository's root;
- the SHA-256 of the code below the header.

No check, test or rewrite of a file SHALL depend on the commit.

The code below the header SHALL be the same bytes on every host for the same inputs. Value lists
SHALL follow the order of the Rust type, not the evaluator's internal order. Each item SHALL name
the spec definition and line it came from.

#### Scenario: Regeneration without a change
- **WHEN** the generator runs twice with the same inputs
- **THEN** the second run reports every file unchanged and rewrites none, headers included

#### Scenario: The same inputs at another commit
- **WHEN** the generator runs again on the same files at another commit, or in a clone without
  history
- **THEN** every header names the same SHA-256 of the inputs, and the run rewrites no file

#### Scenario: The same priest whichever root module is loaded
- **WHEN** the generator loads the priest through its own root module or through `MCSynodCluster.tla`
- **THEN** the priest's code below every header is identical, and only the cluster's root adds `src/cluster/` and its entries in `src/lib.rs`

### Requirement: One file names an example's folders
The file `config.path` SHALL name every folder of a specification, each as a path from the file's own
folder: `spec`, `config` (the models), `lib`, `paper` and `out`. The loader, the generator, the
check crates and the scripts SHALL read it when they run, from the nearest folder above that holds
one. No code below a header and no receipt SHALL hold a path to one of these folders; a check crate
SHALL name its configuration by file name. The generator SHALL write the file beside the spec
folder when the out folder has none at or above it, the spec folder holds a module, and the models
and the out folder lie below the folder that holds the spec folder. It SHALL NOT change an existing
one.

#### Scenario: A folder moves
- **WHEN** the models move to another folder and the line `config` of `config.path` names it
- **THEN** the check crates, built before the move, load their model, and a regeneration writes the same code below every header

#### Scenario: A specification without the file
- **WHEN** the generator runs on a specification whose out folder has no `config.path` at or above it
- **THEN** it writes one beside the spec folder that names the folders of the run, and says so

### Requirement: The cluster is generated
When the root module is a cluster in `TLA-core`, the generator SHALL add to the crate, without
allocation or panic:
- a state struct named after the module, `Copy`, `Eq` and `Hash`, holding the nodes as an array
  over the node ids, the network as a bitset struct over `Message`, and each history variable typed
  from `TypeOK`;
- `init`, the single initial state; the generator refuses an `Init` that admits several;
- an `Action` of a node id and an `Event`, and `actions`, an iterator over each node with each
  local event, then each message in the network delivered to its addressee;
- `next(action)`, `None` exactly where the guard is false, else the state the action's
  assignments give;
- a predicate for each `INVARIANT` of the configuration the printer translates.

The crate docs SHALL name the claims left to the checks: the invariants it does not translate and
the `PROPERTY` entries. The generator SHALL refuse nodes that are not a function from the node
ids to `Node`, a network that is not a set of `Message`, a message whose addressee field is not a
node id, and a history variable it cannot size, naming each and its location.

#### Scenario: The Synod cluster
- **WHEN** the generator runs on `MCSynodCluster.cfg`
- **THEN** `paxos_single` holds `SynodCluster` with the predicate `consistent`, its docs leave `TypeOK`, `OutcomeChosen` and `VotingSpec` to the checks, and a breadth-first search from `init` reaches 3,085,868 distinct states over 15,662,381 successful `next` calls

#### Scenario: A small cluster against tla-rs
- **WHEN** a fixture cluster is generated, compiled with debug assertions and explored from `init`
- **THEN** each state's successors equal those `tla-rs` computes, by value and by count

### Requirement: The obligations are checked before publishing
The generator SHALL check the model's obligations before it writes anything and SHALL refuse to
write when one fails, naming it. `--skip_obligations` SHALL skip the check.
`--obligation_budget=<n>` SHALL set the obligations' budget of evaluations a check, 2*10^8 by
default; the headers record it, and the check crate's obligations run with it.

#### Scenario: An arm past the budget
- **WHEN** an arm needs more evaluations than `--obligation_budget` allows
- **THEN** the generator writes nothing and names the arm, its evaluations and the budget

#### Scenario: A step that leaves the node's type
- **WHEN** an arm of `Step` sets a node field past its declared range
- **THEN** the generator writes nothing and names the arm and the field

### Requirement: Publishing guards the output folder
The generator SHALL format its output in a staging folder and then publish it file by file:
- a file whose recorded hash and content both equal the new hash stays as it is;
- a file edited by hand is replaced;
- a generated file the run no longer produces is removed;
- a file under `src/` or `tests/` without the generated header stops the run before anything is
  written.

#### Scenario: A hand edit
- **WHEN** a generated constant is edited by hand and the generator runs again
- **THEN** that file alone is rewritten

#### Scenario: A file the generator did not write
- **WHEN** `src/` or `tests/` holds a file without the generated header
- **THEN** the generator stops before writing anything and names the file

### Requirement: The generated crate is committed and held fresh
Each generated crate SHALL be committed and SHALL be a workspace member, so the workspace's build,
tests and lints cover it without the generator. `make check-generated` SHALL check every
generated file against the hash in its header. When `ULTRASTATE_GENERATOR` names the generator
binary, it SHALL also replay each recorded command once into a temporary folder, with the obligations skipped,
and compare the files of each crate it writes:
- a crate it writes that is not committed SHALL fail the check;
- a committed crate whose header names another SHA-256 of the inputs SHALL fail the check;
- a committed crate with the same inputs and other code lags behind the generator: the check SHALL name the crate
  and the files that differ, and SHALL NOT fail.

Without the binary it SHALL report the regeneration as skipped.

#### Scenario: A model change nobody regenerated for
- **WHEN** `MaxDecree` is changed in `MCSynodCluster.cfg` and the crate is not regenerated
- **THEN** `make check-generated` with the generator fails and names the files that differ

#### Scenario: A comment nobody regenerated for
- **WHEN** only a comment of `SynodPriest.tla` changes and the crate is not regenerated
- **THEN** `make check-generated` with the generator fails and names the crate, whether or not its code differs

#### Scenario: A generator change nobody regenerated for
- **WHEN** the generator writes other code for a committed crate whose inputs did not change
- **THEN** `make check-generated` with the generator passes, and names the crate and the files that lag

#### Scenario: A hand edit in CI
- **WHEN** a committed generated file is edited
- **THEN** `make check-generated` fails without the generator, naming the file

### Requirement: A check crate for a single state machine
For a root module that defines `Node`, `Event`, `Step` and `InitNode` but no cluster, the generator SHALL write with
`--check_crate` a check crate whose model starts at `InitNode` and applies `Step` for any event of `Event`. Its modes
`plain`, `steps`, `edges`, `obligation_steps`, `alpha` and `receipt` SHALL check what they check for a cluster, and the
receipt SHALL name the machine's model.

#### Scenario: A table of deadlines is checked
- **WHEN** the generator runs with `--check_crate` on a specification of a table of deadlines without a cluster
- **THEN** it writes `<name>_check`, and its modes `steps` and `edges` explore the table and pass

#### Scenario: A cluster is checked as before
- **WHEN** the generator runs with `--check_crate` on a cluster
- **THEN** the check crate is the same as before this change

### Requirement: The core for production sizes
With `--sizes=<configuration>` the generator SHALL load, type and check the model from its own configuration, and print
the core with the integer constants of the given one. It SHALL read a domain `a..b` over literals and integer constants as
an interval without listing its values, and SHALL refuse every other definition that depends on a resized constant,
naming the constant and the place. The given configuration SHALL hold an integer for each integer constant of the model
and nothing else. With `--check_crate` the generator SHALL refuse sizes other than the model's own, which
`--sizes=<the model's configuration>` gives. Without the option the generated code SHALL be what it is today.

#### Scenario: A table for production
- **WHEN** the core of the table is generated with 65,536 slots and times `0..2^63-1` as its production sizes
- **THEN** the generator finishes within its tests' memory and time limits, and the core's table holds 65,536 slots

#### Scenario: A set that a size filters
- **WHEN** a definition the core uses is `{t \in 0..MaxTime : t % 2 = 0}` and `--sizes` changes `MaxTime`
- **THEN** the generator refuses it and names `MaxTime`

#### Scenario: The checked core prints as the shipped one
- **WHEN** the generator runs with `--check_crate` and `--sizes` names the model's own configuration
- **THEN** it writes the core in the form of the production core at the model's sizes, and the check crate's modes pass

### Requirement: The same code at both sizes
`scripts/same-but-constants.py` SHALL compare the checked core with the shipped one, and refuse the pair unless both come
from the same specification, model and options and differ only in comments, layout, the type `Int` stores, and integer
literals that give the same constant, the same interval bound or the same interval's number of values in the two
configurations.

#### Scenario: Only the sizes differ
- **WHEN** the script runs on the table's two configurations
- **THEN** it passes

#### Scenario: A step arm differs
- **WHEN** a test plants a difference in a step arm of one core
- **THEN** the script fails and names the file and the line

#### Scenario: A literal of another constant
- **WHEN** two constants are equal in the model and a test plants the production value of one in the place of the other
- **THEN** the script fails and names both literals and those that the sizes give

### Requirement: Unsigned storage
With `--unsigned` the generator SHALL store integers in the narrowest unsigned type that holds every stored value, up to
`u64`, and compute in `i64`. It SHALL refuse a stored domain with a negative value and an expression that may leave
`i64`. Without the option the generated code SHALL be what it is today.

#### Scenario: A time in nanoseconds
- **WHEN** a field's domain is `0..2^63-1` and the generator runs with `--unsigned`
- **THEN** the field is a `u64`

#### Scenario: A negative sentinel
- **WHEN** a field's domain holds `-1` and the generator runs with `--unsigned`
- **THEN** the generator refuses the domain and names it

#### Scenario: The examples are unchanged
- **WHEN** every example is generated without `--unsigned`
- **THEN** its output equals the committed output byte for byte

### Requirement: The step in place
With `--in_place` the generator SHALL also write `step_in_place(&mut Node, Event) -> Out`, which changes the node where
it lies and gives the output `step` gives, and the check crate SHALL compare the two on every pair of node and event on
which it compares `step` with tla-rs.

#### Scenario: Both steps agree
- **WHEN** the check crate's tests run on a core generated with `--in_place`
- **THEN** for every pair of node and event they apply, `step_in_place` leaves the node `step` returns and gives the same output

#### Scenario: A step in place that differs
- **WHEN** a test plants a missing assignment in `step_in_place`
- **THEN** the check crate's modes `steps` and `obligation_steps` fail and name the node and the event

### Requirement: A manifest that stands alone
With `--manifest=standalone` the generator SHALL write manifests that inherit nothing from the host's workspace: they
SHALL take `edition`, `rust-version`, `version`, `license` and `publish` from `crate.toml` beside the specification's
`config.path`, and name UltraState's crates by git and the branch `main`. The core SHALL have no dependency. Neither a
check crate nor a core printed with `--sizes` and `--check_crate` SHALL be published, whatever `crate.toml` states. The
generator SHALL refuse a `crate.toml` that does not state each of the five keys once.

#### Scenario: Built in a workspace that declares nothing
- **WHEN** the core and its check crate are generated with `--manifest=standalone` into a workspace without
  `[workspace.package]`, `[workspace.lints]` or `[workspace.dependencies]`
- **THEN** both build, and the check crate's modes run

