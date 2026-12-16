## MODIFIED Requirements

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
