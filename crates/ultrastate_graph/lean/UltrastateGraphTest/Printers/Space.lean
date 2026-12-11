-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Emit.Module
import UltrastateGraph.Core.Obliged
import UltrastateGraphTest.Printers.Rng

/-!
The values of a program's types the printers' checks offer: every value
of a type of at most `budget` values; else its edges and values drawn from
the seed.

The edges of a type: of a domain, its bounds, its representation's
limits, and its predicate's constants and moduli, each with its
neighbours, and `-1`, `0`, `1`, those in the domain, with its least and
greatest value; of an integer type, its limits and their neighbours, and
`-1` to `2`; of a compound type, its parts' edges, one part at a time away
from a base of every part's first edge and a base of every part's last. A record's values satisfy its relation; its ghost fields hold
`Val.erased`, as in an erased program.
-/

namespace UltrastateGraphTest.Printers

open UltrastateGraph.Core
open UltrastateGraph.Emit

/-- The most values a type is checked over exhaustively: every value of a
representation of 16 bits. -/
def budget : Nat := 2 ^ 16

/-- How many values are drawn from the seed for a type of more than
`budget` values. -/
def draws : Nat := 10000

/-- How many tries a draw of a value its record's relation admits takes
before it falls back to an edge. -/
def tries : Nat := 64

/-- `a * b`, at most `budget + 1`. -/
def satMul (a b : Nat) : Nat := min (budget + 1) (a * b)

/-- `a + b`, at most `budget + 1`. -/
def satAdd (a b : Nat) : Nat := min (budget + 1) (a + b)

/-- Every choice of one element from each list, in order. -/
def product {α : Type} : List (List α) → List (List α)
  | [] => [[]]
  | xs :: xss => xs.flatMap fun x => (product xss).map (x :: ·)

/-- For each base and each position `i`, the base with its element at `i`
replaced by each of `choices[i]`; each base itself first. -/
def oneAtATime {α : Type} (bases : List (List α)) (choices : List (List α)) : List (List α) :=
  bases.flatMap fun b =>
    b :: (choices.zipIdx.flatMap fun (cs, i) => cs.map fun c => b.set i c)

/-- `xs` without repetitions, each kept where it first stands. -/
def nub {α : Type} [BEq α] (xs : List α) : List α :=
  (xs.foldl (fun (acc : Array α) x => if acc.contains x then acc else acc.push x) #[]).toList

/-- The integers from `d.lo` to `d.hi` that `d` holds, in order. -/
def domainValues (d : Domain) : Array Int := Id.run do
  let mut acc := #[]
  for i in [0:d.span] do
    let x := d.lo + i
    if d.mem x then acc := acc.push x
  return acc

/-- The constants of a term: its literals, and its moduli. -/
def _root_.UltrastateGraph.Core.Term.consts : Term → List Int
  | .var _ => []
  | .lit c => [c]
  | .rem t m => (m : Int) :: t.consts

/-- The constants of a predicate. -/
def _root_.UltrastateGraph.Core.Pred.consts : Pred → List Int
  | .true_ => []
  | .cmp _ a b => a.consts ++ b.consts
  | .and p q | .or p q => p.consts ++ q.consts
  | .not p => p.consts

/-- The edge integers of a domain within its representation `r`, in the
domain or not, in order: its bounds, `r`'s limits, and its predicate's
constants and moduli, each with its neighbours, and `-1`, `0`, `1`. -/
def domainEdges (d : Domain) (r : Rep) : List Int :=
  let near (x : Int) : List Int := [x - 1, x, x + 1]
  let xs := near d.lo ++ near d.hi ++ [r.min, r.min + 1, r.max - 1, r.max, -1, 0, 1] ++
    d.pred.consts.flatMap near
  (nub (xs.filter r.holds)).mergeSort (· ≤ ·)

/-- The edge integers of a representation: its limits and their
neighbours, and `-1` to `2`. -/
def repEdges (r : Rep) : List Int :=
  nub ([r.min, r.min + 1, -1, 0, 1, 2, r.max - 1, r.max].filter r.holds)

/-- The edge integers of domain `d` that lie in it, with its least and
greatest value. -/
def domainMembers (d : Domain) : List Int :=
  match d.rep? with
  | some r =>
    let ends := [d.firstFrom d.lo 1 budget, d.firstFrom d.hi (-1) budget].filterMap id
    (nub ((domainEdges d r).filter d.mem ++ ends)).mergeSort (· ≤ ·)
  | none => []

/-- A program's types, as the printers' checks offer them. -/
structure Space where
  prog : Prog
  /-- The program's domains and the length domain of each sequence
  capacity it uses. -/
  domains : List Domain
  /-- The values of each domain that spans at most `budget` integers. -/
  values : List (String × Array Int)

/-- The space of an erased program. -/
def Space.of (p : Prog) : Space :=
  let lens := (dedup (p.seqs.map (·.2))).map lenDomain
  let doms := p.domains ++ lens
  { prog := p, domains := doms,
    values := doms.filterMap fun d => if d.span ≤ budget then some (d.name, domainValues d) else none }

namespace Space

variable (s : Space)

/-- The domain named `n`. -/
def domain? (n : String) : Option Domain :=
  s.domains.find? (·.name == n)

/-- Whether `v` is a value of `t`, its records' relations included. -/
def conforms (t : Ty) (v : Val) : Bool :=
  (s.prog.ctx "").conforms t v

/-- The fields of record `r`, each with whether it is a ghost field. -/
def fields (r : String) : List (String × Ty × Bool) :=
  match s.prog.record? r with
  | some d => d.fields.map fun (f, t) => (f, t, d.isGhost f)
  | none => []

/-- The variants of enumeration `e`. -/
def variants (e : String) : List Variant :=
  ((s.prog.enum? e).map (·.variants)).getD []

/-- How many values `t` has, at most `budget + 1`: of a record, how many
its fields have, its relation left out. -/
partial def size : Ty → Nat
  | .bool => 2
  | .int r => min (budget + 1) (2 ^ r.bits)
  | .dom d =>
    match s.values.find? (·.1 == d) with
    | some (_, vs) => vs.size
    | none => budget + 1
  | .record r =>
    (s.fields r).foldl (fun n (_, t, ghost) => if ghost then n else satMul n (size t)) 1
  | .enum e =>
    (s.variants e).foldl (fun n v => satAdd n (v.fields.foldl (fun m (_, t) => satMul m (size t)) 1)) 0
  | .arr t n => (List.replicate n (size t)).foldl satMul 1
  | .seq t n =>
    let k := size t
    (List.range (n + 1)).foldl (fun (acc : Nat × Nat) _ => (satAdd acc.1 acc.2, satMul acc.2 k)) (0, 1) |>.1
  | .opt t => satAdd 1 (size t)

/-- The representation of domain `d`. -/
def rep (d : String) : Rep :=
  ((s.domain? d).bind (·.rep?)).getD .u64

/-- A record of the values of its fields that are no ghost fields, each
ghost field holding `Val.erased`. -/
def record (r : String) (visible : List Val) : Val :=
  let rec go : List (String × Ty × Bool) → List Val → List Val
    | [], _ => []
    | (_, _, true) :: fs, vs => Val.erased :: go fs vs
    | (_, _, false) :: fs, v :: vs => v :: go fs vs
    | (_, _, false) :: fs, [] => go fs []
  .record r (go (s.fields r) visible)

/-- The types of the fields of record `r` that are no ghost fields. -/
def visible (r : String) : List Ty :=
  (s.fields r).filterMap fun (_, t, ghost) => if ghost then none else some t

/-- Every value of `t`, for a type of at most `budget` values. -/
partial def all : Ty → List Val
  | .bool => [.bool false, .bool true]
  | .int r => (List.range (2 ^ r.bits)).map fun (i : Nat) => Val.int (r.min + Int.ofNat i) r
  | .dom d =>
    match s.values.find? (·.1 == d) with
    | some (_, vs) => vs.toList.map (.int · (s.rep d))
    | none => []
  | .record r => ((product ((s.visible r).map all)).map (s.record r)).filter (s.conforms (.record r))
  | .enum e => (s.variants e).flatMap fun v =>
    (product (v.fields.map (all ·.2))).map (.variant v.name)
  | .arr t n => (product (List.replicate n (all t))).map .arr
  | .seq t n => (List.range (n + 1)).flatMap fun k => (product (List.replicate k (all t))).map (.seq n)
  | .opt t => .opt none :: (all t).map (.opt ∘ some)

/-- The edges of `t`, values of `t`. -/
partial def edges : Ty → List Val
  | .bool => [.bool false, .bool true]
  | .int r => (repEdges r).map (.int · r)
  | .dom d =>
    match s.domain? d with
    | some dom => (domainMembers dom).map (.int · (s.rep d))
    | none => []
  | .record r =>
    let parts := (s.visible r).map edges
    let bases := nub [parts.map (·.head?.getD default), parts.map (·.getLast?.getD default)]
    nub (((oneAtATime bases parts).map (s.record r)).filter (s.conforms (.record r)))
  | .enum e => (s.variants e).flatMap fun v =>
    let parts := v.fields.map (edges ·.2)
    let bases := nub [parts.map (·.head?.getD default), parts.map (·.getLast?.getD default)]
    (nub (oneAtATime bases parts)).map (.variant v.name)
  | .arr t n =>
    let es := edges t
    let uniform := es.map fun e => List.replicate n e
    let base := List.replicate n (es.head?.getD default)
    let ends := if n == 0 then [] else es.flatMap fun e => [base.set 0 e, base.set (n - 1) e]
    (nub (uniform ++ ends)).map .arr
  | .seq t n =>
    let es := edges t
    let lens := nub ([0, 1, n - 1, n].filter (· ≤ n))
    nub (lens.flatMap fun k => if k == 0 then [.seq n []] else es.map fun e => .seq n (List.replicate k e))
  | .opt t => .opt none :: (edges t).map (.opt ∘ some)

/-- A value of `t` drawn from the seed: an integer one of its edges one
time in four, else any of its type; a record one its relation admits, or
its first edge if `tries` draws found none. -/
partial def draw : Ty → G Val
  | .bool => do pure (.bool ((← word) % 2 == 1))
  | .int r => do
    if (← word) % 4 == 0 then
      pure (.int (((← pick (repEdges r).toArray)).getD 0) r)
    else
      pure (.int (r.ofBits ((← word).toNat % 2 ^ r.bits)) r)
  | .dom d => do
    let some dom := s.domain? d | pure default
    let r := s.rep d
    if (← word) % 4 == 0 then
      return .int ((← pick (domainMembers dom).toArray).getD dom.lo) r
    match s.values.find? (·.1 == d) with
    | some (_, vs) => pure (.int ((← pick vs).getD dom.lo) r)
    | none =>
      for _ in [0:tries] do
        let x ← between dom.lo dom.hi
        if dom.mem x then return .int x r
      pure (.int ((domainMembers dom).head?.getD dom.lo) r)
  | .record r => do
    for _ in [0:tries] do
      let v := s.record r (← (s.visible r).mapM draw)
      if s.conforms (.record r) v then return v
    pure ((s.edges (.record r)).head?.getD default)
  | .enum e => do
    let vs := (s.variants e).toArray
    let some v ← pick vs | pure default
    pure (.variant v.name (← v.fields.mapM (draw ·.2)))
  | .arr t n => do pure (.arr (← (List.replicate n t).mapM draw))
  | .seq t n => do
    let k ← below (n + 1)
    pure (.seq n (← (List.replicate k t).mapM draw))
  | .opt t => do
    if (← word) % 2 == 0 then pure (.opt none) else pure (.opt (some (← draw t)))

/-- The values of `t` the checks offer: every one for a type of at most
`budget` values; else its edges, then `draws` values drawn from the seed. -/
def offered (t : Ty) : G (List Val) := do
  if s.size t ≤ budget then pure (s.all t)
  else
    let es := s.edges t
    let ds ← (List.replicate draws t).mapM s.draw
    pure (es ++ ds)

end Space

end UltrastateGraphTest.Printers
