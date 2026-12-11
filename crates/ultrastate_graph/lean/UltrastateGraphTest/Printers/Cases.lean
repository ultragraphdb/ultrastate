-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Emit.Analysis
import UltrastateGraphTest.Printers.Space

/-!
The printers' check cases of a program: for each generated constructor and
function, inputs and what their `Core` meaning gives, one case a line.

A value is written as tokens separated by spaces, its type known to the
reader: an integer in decimal, a boolean `0` or `1`, a record its fields
that are no ghost fields, an enumeration its variant's position and then
its fields, an array its elements, a sequence its length and then its
elements, an option `0`, or `1` and its value. Every line but a comment is
a kind, a name, the inputs, `=` and the expected tokens:

* `d <domain> <x> = <x or ->`: `new(x)` of a domain, `-` for `None`
  (`Domain.mem`);
* `r <record> <fields> = <fields or ->`: `new` of a record, `-` when its
  relation refuses the fields (`Pred.eval`);
* `s <state>`: a state the state's record admits, the `n`th such line
  numbered `n - 1`; its own case, `new` and the getters giving it back;
* `f <function> <state number> <event> <arguments> = <state> | <outbox> | <result>`:
  a call (`Core.eval`), the state after written as `~` if it is the state
  before, as `*` and the changed tokens `position:token` if it has as many
  tokens, else as `#` and its tokens; `= ! <fault>` where `Core.eval`
  faults, which the reader counts and runs, comparing nothing but that it
  does not panic, since the generated Rust is exact only where the
  obligations (G3) hold.

A machine's `start` and `dispatch` cases follow (`MachineCases.lean`).
-/

namespace UltrastateGraphTest.Printers

open UltrastateGraph.Core
open UltrastateGraph.Emit

namespace Space

variable (s : Space)

/-- The tokens of `v`, a value of `t`. -/
partial def enc : Ty → Val → List String
  | .bool, .bool b => [if b then "1" else "0"]
  | .int _, .int x _ | .dom _, .int x _ => [toString x]
  | .record r, .record _ vs =>
    ((s.fields r).zip vs).flatMap fun ((_, t, ghost), v) => if ghost then [] else enc t v
  | .enum e, .variant n vs =>
    match (s.variants e).zipIdx.find? (·.1.name == n) with
    | some (var, i) => toString i :: (var.fields.zip vs).flatMap fun ((_, t), v) => enc t v
    | none => ["?"]
  | .arr t _, .arr vs => vs.flatMap (enc t)
  | .seq t _, .seq _ vs => toString vs.length :: vs.flatMap (enc t)
  | .opt _, .opt none => ["0"]
  | .opt t, .opt (some v) => "1" :: enc t v
  | _, _ => ["?"]

end Space

/-- The state after a call written against the state before: `~` if they
are equal, `*` and each changed `position:token` if they have as many
tokens, `#` and every token after otherwise. -/
def stateDiff (before after : List String) : List String :=
  if before == after then ["~"]
  else if before.length == after.length then
    "*" :: ((before.zip after).zipIdx.filterMap fun ((b, a), i) => if b == a then none else some s!"{i}:{a}")
  else "#" :: after

/-- A fault's short name. -/
def Fault.tag : Fault → String
  | .overflow _ => "overflow"
  | .index _ => "index"
  | .divZero _ => "divZero"
  | .shift _ => "shift"
  | .domain _ => "domain"
  | .capacity _ => "capacity"
  | .noArm _ => "noArm"
  | .type_ _ _ => "type"
  | .ghost f => s!"ghost-{Fault.tag f}"

/-- What the cases of a program came to: how many lines of each kind, and
how many calls `Core.eval` faulted on. -/
structure Tally where
  domains : Nat := 0
  records : Nat := 0
  states : Nat := 0
  calls : Nat := 0
  faults : Nat := 0
  deriving Repr

/-- The integers a domain's `new` is checked over: every integer of its
representation `r` of up to 16 bits; else its edges, in it or not, then
`draws` integers drawn from the seed, half from its representation and half
from its bounds widened by one. -/
def domainInputs (d : Domain) (r : Rep) : G (List Int) := do
  if r.bits ≤ 16 then return (List.range (2 ^ r.bits)).map fun (i : Nat) => r.min + Int.ofNat i
  let ds ← (List.range draws).mapM fun i => do
    if i % 2 == 0 then pure (r.ofBits ((← word).toNat % 2 ^ r.bits))
    else between (max r.min (d.lo - 1)) (min r.max (d.hi + 1))
  pure (domainEdges d r ++ ds)

namespace Space

variable (s : Space)

/-- The field values a record's `new` is checked over, its relation left
out: every choice of its fields' values if there are at most `budget`;
else their edges, one field at a time, then `draws` choices drawn from the
seed. -/
def recordInputs (r : String) : G (List (List Val)) := do
  let ts := s.visible r
  if s.size (.record r) ≤ budget then return product (ts.map s.all)
  let parts := ts.map s.edges
  let bases := nub [parts.map (·.head?.getD default), parts.map (·.getLast?.getD default)]
  let ds ← (List.range draws).mapM fun _ => ts.mapM s.draw
  pure (nub (oneAtATime bases parts) ++ ds)

/-- The states the function cases start from: the state record's edges,
then every state it admits if it has at most `budget` values, else `draws`
states drawn from the seed. -/
def states : G (Array Val) := do
  let t := Ty.record s.prog.state
  let es := s.edges t
  let rest ← if s.size t ≤ budget then pure (s.all t) else (List.replicate draws t).mapM s.draw
  pure (es ++ rest).toArray

/-- The inputs of function `f`: each a state's number in `pool`, whose
first `edgeCount` are the state's edges, then the event and the arguments.
Every input if there are at most `budget`; else the edges combined (all
of them if there are at most `budget`, else one part at a time), then
`draws` inputs drawn from the seed. A function that does not take the
event is offered the event's first edge only. -/
def callInputs (f : Fn) (pool : Array Val) (edgeCount : Nat) : G (List (Nat × List Val)) := do
  let ev := Ty.enum s.prog.event
  let takes := takesEvent s.prog f.name
  let fixed := (s.edges ev).head?.getD default
  let tys := f.params.map (·.2)
  let stateSize := s.size (.record s.prog.state)
  let evSize := if takes then s.size ev else 1
  let total := tys.foldl (fun n t => satMul n (s.size t)) (satMul stateSize evSize)
  let num (i : Nat) : Val := .int i .u64
  let unnum : Val → Nat
    | .int i _ => i.toNat
    | _ => 0
  let split : List Val → Nat × List Val
    | i :: rest => (unnum i, rest)
    | [] => (0, [])
  if total ≤ budget then
    let ids := (List.range (pool.size - edgeCount)).map (num <| edgeCount + ·)
    let evs := if takes then s.all ev else [fixed]
    return (product (ids :: evs :: tys.map s.all)).map split
  let ids := (List.range edgeCount).map num
  let evs := if takes then s.edges ev else [fixed]
  let parts := ids :: evs :: tys.map s.edges
  let combined := parts.foldl (fun n p => satMul n p.length) 1
  let edgeInputs := if combined ≤ budget then product parts
    else oneAtATime (nub [parts.map (·.head?.getD default), parts.map (·.getLast?.getD default)]) parts
  let ds ← (List.range draws).mapM fun _ => do
    let i ← below pool.size
    let e ← if takes then s.draw ev else pure fixed
    pure (num i :: e :: (← tys.mapM s.draw))
  pure ((edgeInputs ++ ds).map split)

end Space

/-- The states the function cases of the module of `name` start from,
drawn from the seed of its name. -/
def statePool (name : String) (s : Space) : Array Val :=
  (s.states.run (Rng.of s!"{name}/states")).1

/-- Writes the cases of program `p`, the erased program the module of
`name` is printed from, to `out`, and what they came to. -/
def writeCases (name : String) (p : Prog) (out : IO.FS.Stream) : IO Tally := do
  let s := Space.of p
  let mut tally : Tally := {}
  out.putStrLn s!"# the printers' cases of `{name}`, seed {seed}"
  for d in s.domains do
    let some r := d.rep? | continue
    let (xs, _) := (domainInputs d r).run (Rng.of s!"{name}/domain/{d.name}")
    for x in xs do
      out.putStrLn s!"d {d.name} {x} = {if d.mem x then toString x else "-"}"
      tally := { tally with domains := tally.domains + 1 }
  for rd in p.records do
    let (inputs, _) := (s.recordInputs rd.name).run (Rng.of s!"{name}/record/{rd.name}")
    for vs in inputs do
      let v := s.record rd.name vs
      let toks := (s.visible rd.name).zip vs |>.flatMap fun (t, v) => s.enc t v
      let expected := if s.conforms (.record rd.name) v then toks else ["-"]
      out.putStrLn s!"r {rd.name} {" ".intercalate toks} = {" ".intercalate expected}"
      tally := { tally with records := tally.records + 1 }
  let stateTy := Ty.record p.state
  let pool := statePool name s
  let encoded := pool.map (s.enc stateTy)
  for toks in encoded do
    out.putStrLn s!"s {" ".intercalate toks}"
  tally := { tally with states := pool.size }
  let edgeCount := (s.edges stateTy).length
  let evTy := Ty.enum p.event
  let outTy := Ty.seq (.enum p.output) p.outbox
  for f in p.fns do
    let (inputs, _) := (s.callInputs f pool edgeCount).run (Rng.of s!"{name}/fn/{f.name}")
    for (i, ev, args) in inputs.filterMap (fun (i, vs) => match vs with
        | ev :: args => some (i, ev, args)
        | [] => none) do
      let state := pool[i]!
      if !p.isInput f.name state ev args then continue
      let given := s!"f {f.name} {i} {" ".intercalate (s.enc evTy ev ++ (f.params.zip args).flatMap fun ((_, t), a) => s.enc t a)}"
      match eval p f.name state ev args with
      | .ok o =>
        let after := stateDiff encoded[i]! (s.enc stateTy o.state)
        let outbox := s.enc outTy (.seq p.outbox o.out)
        let result := match f.result, o.result with
          | some (t, _), some v => s.enc t v
          | _, _ => []
        out.putStrLn s!"{given} = {" ".intercalate (after ++ ["|"] ++ outbox ++ ["|"] ++ result)}"
      | .error fault =>
        out.putStrLn s!"{given} = ! {Fault.tag fault}"
        tally := { tally with faults := tally.faults + 1 }
      tally := { tally with calls := tally.calls + 1 }
  pure tally

end UltrastateGraphTest.Printers
