# Rocq proofs

`lib/` is the shared library, under the logical name `UltraState`. The proof of a specification lies in the folder `rocq/`
beside its `spec/`; `rocq_gen` writes the files below `rocq/out/`.

| File in `lib/` | What it holds |
|---|---|
| `Ranges.v` | integer ranges as lists, `CHOOSE` over a range, least and greatest elements |
| `Majority.v` | the members `0..N-1`, sets of them, majorities, and that two majorities meet |
| `Update.v` | `[f EXCEPT ![k] = v]` |
| `Finite.v` | propositions decided by a Boolean function, subsets, unions of comprehensions |
| `Cluster.v` | reachable states, the successors of a cluster's state, the next state as sets and as lists |
| `Sequences.v` | `Len`, `s[i]` and `s = <<>>` on lists; a file imports it only where it uses them |
| `Tactic.v` | the parts of the proof tactic that name nothing of a specification |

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
| R16 | a sequence; `Len`, `Append`, `\o`, `s[i]` | a list; `len`, `++`, `elt d s i`, where `d` is a fixed value of the element's type |
| R17 | a set of strings | an inductive with one constructor for each, and its equality |
| R18 | `CHOOSE x \in a..b : P(x)` | the first such `x`; right wherever at most one satisfies `P` |
| R19 | `{NoVote} \cup [...]` | one record, of which `NoVote` is a value |
| R20 | `=` of nodes | `NodeEq`: field by field, a function's values on its set |
| R21 | `\E q \in SUBSET S` | `SubsetOf S q`: each subset is one function |
| R22 | a definition that the configuration replaces, `Ballot <-[Voting] MCBallot` | the replacement |
| R23 | an operator of an `INSTANCE` | its definition with the substitutions made |

`InitNode`, `Step` and the operators they use are programs over `Z`, `bool`, lists, records and inductives. Propositions begin
with the states of the cluster.

R20 and R21 are what makes the translation computable. A function of a node is defined on all integers in Rocq and on its set
alone in TLA+, so Rocq's `=` on nodes would tell apart what TLA+ does not.

TLA+ gives `s[i]` no value beyond the ends of `s`; `elt d s i` is `d` there. The comparison counts the states in which TLA+
gives a property no value.

## The executable form

`Exec.v` gives `Init`, `Next` and the properties once more, over states whose sets are lists, and proves for every size:

- `init_ok`: the initial state is the specification's, and its only one;
- `next_sound` and `next_complete`: the listed successors of a state are its successors under `Next`, and all of them;
- `<Property>_ok`: the Boolean function decides the property.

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
written, which the next run removes. The command prints the number of cases of each kind for each configuration.

It refuses to write cases that tell too little: an arm of `Step` or an action of `Next` never taken or never left untaken, a
property never true or never false, a constant that has one value at all configurations, assumptions that hold at none. It
names each conjunct of a property that no case shows false by itself, without refusing.
