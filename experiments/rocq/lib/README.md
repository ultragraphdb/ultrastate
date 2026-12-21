# The shared Rocq library

Code that every translation from TLA+ to Rocq needs, written once. A lemma
file imports it with `From UltraState Require Import …` and is compiled with
`rocq compile -Q <this folder> UltraState`. The receipt binary
(`add-receipt-binary`) takes the SHA-256 of every file here into each Rocq
record, so a change to any of them proves every lemma again.

| File | What it holds |
|---|---|
| `Ranges.v` | integer ranges as lists (`zr`), membership, `CHOOSE` over a range (`choose`), and the least and greatest element a `CHOOSE` of an extremum names (`least_exists`, `max_exists`) |
| `Majority.v` | the members `0..N-1`, boolean sets (`card`, `majb`, `subsetb`), majorities as predicates (`MajP`), and `majorities_meet` |
| `Update.v` | function update, TLA+'s `[f EXCEPT ![k] = v]` |
| `Tactic.v` | the specification-independent tactic: normalization, instantiation over the unary predicates a specification names, over boolean sets, and by unification with a fact of any arity, frame pruning, the bounded closer, the witness rule |

## How a specification uses it

The definitions over N take N as their first argument. A specification
names them in its own terms with abbreviations inside its section, so its
text keeps the names of its TLA+ module:

```coq
Local Abbreviation priests := (members N).
Local Abbreviation Priest := (Member N).
Local Abbreviation majb := (Majority.majb N).
```

An abbreviation cannot be unfolded by its own name: a proof unfolds the
library's constant (`unfold Member`, `unfold Majority.majb`).

The specification's tactic file keeps only its names (constructors to
inject, the predicates whose facts drive instantiation, the definitions to
unfold, the protocol-family lemmas) and composes the shared parts:

```coq
Ltac norm := repeat first [ norm_core | norm_spec ]; subst.
Ltac saturate := repeat first [ sat_unary is_unary | sat_core | sat_spec | sat_arity is_fact | sat_mp ].
```

Those names are what a generator emits from the translation.

## Not yet here

The protocol-family lemmas (`chosen_mono`, `safe_stable`, the step facts)
are stated over each specification's own state record, so each copy names
its fields. They move here once they are stated over abstract fields.
