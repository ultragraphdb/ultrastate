-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Vc

/-!
The obligations of G3 as Lean propositions. A function of a program is
obliged when, on every input its types admit (a state its record and the
record's relation admit, an event of the event's type, and arguments of
its parameters' types), `Core.eval` ends without a fault; each fault names
the obligation it breaks (`Fault.obligation`). `core_obligation` proves a
function obliged: it takes the inputs apart into their fields, each with
its domain's bounds, and runs `core_vc` under the postcondition `True`, so
each operation's condition is settled by `omega` or `decide` where it
arises.
-/

namespace UltrastateGraph.Core

open Lean Meta Elab Tactic

/-- `core_obligation [d, ...] using [h, ...]` proves `p.Obliged fn`: the
inputs taken apart by `core_inputs`, the event only if the function reads
it, then `core_vc` under the postcondition `True`; a call of a function
that one of `h, ...` proves obliged is taken from that obligation, not run. -/
syntax (name := coreObligation) "core_obligation" " [" ident,* "]" (" using" " [" term,* "]")? : tactic

elab_rules : tactic
  | `(tactic| core_obligation [$ids,*] $[using [$obs,*]]?) => do
    -- The obligations of the functions it calls, proved before.
    for (o, i) in ((obs.map (·.getElems)).getD #[]).zipIdx do
      evalTactic (← `(tactic| have $(mkIdent (Name.mkSimple s!"core_ob{i}")):ident := $o))
    let goal ← getMainGoal
    let t ← whnfR (← instantiateMVars (← goal.getType))
    let (p, fn) ← match t.getAppFnArgs with
      | (``Prog.Obliged, #[p, fn]) => pure (p, fn)
      | _ => throwError "core_obligation: the goal is no `Prog.Obliged p fn`"
    let reads ← unsafe evalExpr Bool (mkConst ``Bool) (← mkAppM ``Prog.readsEvent #[p, fn])
    -- The state's and the event's conformance kept whole, under names
    -- `keepFacts` keeps, beside copies tagged to be taken apart.
    let (ok, all, copy) := (mkIdent `core_ok, mkIdent `core_in_all, mkIdent `core_in_copy)
    let (okS, okE) := (mkIdent `core_ok_state, mkIdent `core_ok_event)
    let (inS, inE, inA) := (mkIdent `core_in_s, mkIdent `core_in_e, mkIdent `core_in_a)
    evalTactic (← `(tactic| (
      intro state event args $all:ident
      have $copy:ident := $all:ident
      simp only [Prog.isInput, Bool.and_eq_true] at $all:ident $copy:ident
      obtain ⟨⟨$okS:ident, $okE:ident⟩, $ok:ident⟩ := $all:ident
      obtain ⟨⟨$inS:ident, $inE:ident⟩, $inA:ident⟩ := $copy:ident)))
    unless reads do evalTactic (← `(tactic| clear $inE:ident))
    evalTactic (← `(tactic| core_inputs [$ids,*]))
    -- Each case in turn; the first that fails is the refusal.
    for g in ← getGoals do
      setGoals [g]
      evalTactic (← `(tactic| core_vc [$ids,*]))
      -- A conjunction of facts about the fields, split and settled by
      -- `omega`.
      let _ ← tryTactic (evalTactic (← `(tactic| all_goals (repeat' apply And.intro) <;> omega)))
      -- A fault is refused by `core_vc` where it arises; what is left is
      -- the state at an action's end, held to its record (G3.5).
      for left in ← getGoals do
        left.withContext do
          throwError m!"core_obligation: obligation G3.5, every value assigned to a domain or a record in it, unproved in function {fn}: the state at the action's end needs{indentExpr (← instantiateMVars (← left.getType))}"

end UltrastateGraph.Core
