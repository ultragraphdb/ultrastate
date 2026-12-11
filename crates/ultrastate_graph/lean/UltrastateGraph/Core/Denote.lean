-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.SimpSet
import UltrastateGraph.Core.Eval

/-!
`core_denote`: proves what a call of a `Core` function evaluates to, for
every input the hypotheses admit, so that a theorem about the core may be
proved about a plain Lean function instead.

It unfolds `Core.eval` and the program with `simp`. What is left are the
`if`s whose conditions depend on the inputs. For each, it proves the
condition or its negation by `omega` from the hypotheses, or else splits
the goal into the case where it holds and the case where it does not; it
rewrites the `if` away and unfolds again, until no such `if` is left.
`rfl` or `omega` closes what remains.
-/

namespace UltrastateGraph.Core

attribute [core_eval] eval Prog.table Fn.sem Ctx.conforms Ctx.depth Ty.depth Ctx.conformsN
  Prog.record? Prog.domain? Prog.enum? Prog.fn? Domain.rep? Domain.values Rep.narrowest Rep.holds
  Rep.within Rep.min Rep.max Rep.bits Rep.unsigned Domain.mem Pred.eval Cmp.eval Term.eval Ctx.relEnv
  exec step runCases runCase evalE evalEs evalArm evalArms armBinds Ctx.assign Ctx.placeTy Ctx.write
  Ctx.write.go Ctx.read Ctx.field Ctx.setField Ctx.conform Ctx.binop Ctx.arith Ctx.fit Ctx.ints Ctx.lex
  Ctx.holds Place.inLocal? Ctx.recheck Ctx.visible RecDecl.visibleOf RecDecl.isGhost Ctx.elems Ctx.pos Ctx.at_ Ctx.setAt Ctx.seq Ctx.upTo Ctx.len Ctx.last Ctx.push Ctx.take
  Ctx.drop Ctx.append Ctx.widen Ctx.narrow Ctx.sem? Ctx.emit Ctx.type_ countOf fieldIdx getFrom setFrom Ctx.bindParams Env.find? Env.bind
  Env.bindAll Env.trim Domain.from List.foldlM_nil List.foldlM_cons List.getElem?_set List.getElem_set Except.map bind Except.bind pure Except.pure

open Lean Meta Elab Tactic

/-- The conditions of the `if`s and the `decide`s in `e` that name no bound
variable, the outermost first. A subterm Lean shares is visited once. -/
partial def closedConds (e : Lean.Expr) : Array Lean.Expr :=
  ((go e).run ({}, #[])).2.2
where
  /-- Visits `e`, collecting conditions. -/
  go (e : Lean.Expr) : StateM (Std.HashSet Lean.Expr × Array Lean.Expr) Unit := do
    if (← get).1.contains e then return
    modify fun (seen, acc) => (seen.insert e, acc)
    if e.isAppOfArity ``ite 5 && !(e.getArg! 1).hasLooseBVars then
      modify fun (seen, acc) => (seen, acc.push (e.getArg! 1))
    if e.isAppOfArity ``Decidable.decide 2 && !(e.getArg! 0).hasLooseBVars then
      modify fun (seen, acc) => (seen, acc.push (e.getArg! 0))
    match e with
    | .app f a => do go f; go a
    | .lam _ t b _ | .forallE _ t b _ => do go t; go b
    | .letE _ t v b _ => do go t; go v; go b
    | .mdata _ b | .proj _ _ b => go b
    | _ => pure ()

/-- A proof of `p` by `omega` from the hypotheses, if there is one; by
`decide` for a `p` that names no variable. -/
def byOmega? (p : Lean.Expr) : TacticM (Option Lean.Expr) := do
  let mv ← mkFreshExprMVar p
  let saved ← saveState
  try
    let tac ← if p.hasFVar then `(tactic| omega) else `(tactic| decide)
    let gs ← Tactic.run mv.mvarId! (evalTactic tac)
    if gs.isEmpty then return some (← instantiateMVars mv)
    saved.restore
    return none
  catch _ =>
    saved.restore
    return none

/-- The integer variable and the constant of a condition `x = k` or
`x.toNat = k`, `x` a local integer and `k` a numeral. -/
def varIsConst? (c : Lean.Expr) : MetaM (Option (Lean.Expr × Lean.Expr)) := do
  let some (_, lhs, rhs) := c.eq? | return none
  let x := if lhs.isAppOfArity ``Int.toNat 1 then lhs.getArg! 0 else lhs
  unless x.isFVar && (← inferType x).isConstOf ``Int do return none
  let some k := rhs.nat? <|> rhs.int?.bind (fun i => if i ≥ 0 then some i.toNat else none) | return none
  return some (x, toExpr (k : Int))

/-- Settles one condition named in `t`, an expression of the main goal's
context. A hypothesis that states it or denies it settles it; else, if
`omega` (or `decide`, for a condition that names no variable) proves it or
its negation, the goal gains that as a hypothesis; else the goal splits on
the shallowest condition that binds no variable: on `x = k` for a
condition `x = k` or `x.toNat = k`, with `x` replaced by `k` where it
holds, and on the condition itself for any other. The goals after, each
with the hypothesis that settles the condition, where one does; none if no
condition is left to settle. -/
def settleIn (t : Lean.Expr) : TacticM (Option (List (MVarId × Option FVarId))) := do
  let g ← getMainGoal
  let conds := closedConds (← instantiateMVars t)
  for c in conds do
    for h in ← getLCtx do
      if h.isImplementationDetail then continue
      let same ← withReducible do
        return (← isDefEq h.type c) || (← isDefEq h.type (mkNot c))
      if same then return some [(g, some h.fvarId)]
  for c in conds do
    for p in [c, mkNot c] do
      if let some pf ← byOmega? p then
        let g ← g.assert (← mkFreshUserName `core_fact) p pf
        let (fv, g) ← g.intro1P
        return some [(g, some fv)]
  let simple := conds.filter fun c => (c.find? fun s => s.isForall || s.isLambda).isNone
  let some c := (simple.qsort fun a b => a.approxDepth < b.approxDepth)[0]? | return none
  let name ← mkFreshUserName `core_case
  if let some (x, k) ← varIsConst? c then
    let cases ← g.byCases (← mkEq x k) name
    let pos ← try subst cases.1.mvarId cases.1.fvarId catch _ => pure cases.1.mvarId
    return some [(pos, none), (cases.2.mvarId, some cases.2.fvarId)]
  let cases ← g.byCases c name
  return some [(cases.1.mvarId, some cases.1.fvarId), (cases.2.mvarId, some cases.2.fvarId)]

/-- Settles one condition of the main goal's target, as `settleIn` does. -/
def settleOne : TacticM (Option (List (MVarId × Option FVarId))) := do
  settleIn (← (← getMainGoal).getType)

/-- The main goal with hypothesis `h` rewritten into its target: what `h`
states becomes `True`, what it denies `False`, and the `if`s and
`decide`s on them reduce. -/
def rewriteWith (h : FVarId) : TacticM Unit := withMainContext do
  let g ← getMainGoal
  let mut thms : SimpTheorems := {}
  thms ← thms.add (.fvar h) #[] (mkFVar h)
  for n in [``ite_true, ``ite_false, ``decide_true, ``decide_false, ``eq_self_iff_true,
            ``Bool.false_eq_true, ``not_false_eq_true, ``not_true_eq_false] do
    thms ← thms.addConst n
  let ctx ← Simp.mkContext (simpTheorems := #[thms]) (congrTheorems := ← getSimpCongrTheorems)
  match ← simpTarget g ctx #[← Simp.getSimprocs] with
  | (some g', _) => replaceMainGoal [g']
  | (none, _) => replaceMainGoal []

/-- Unfolds with `step` and settles conditions, goal by goal, until each
goal is closed, has no condition left, or `fuel` settlements were made. A
settled condition is rewritten away at once with the hypothesis that
settles it, so no condition is settled twice. -/
partial def denote (step : TacticM Unit) (fuel : Nat) : TacticM Unit := do
  let mut left : Array MVarId := #[]
  for g in (← getGoals) do
    setGoals [g]
    let _ ← tryTactic step
    if (← getGoals).isEmpty then continue
    if (← tryTactic (evalTactic (← `(tactic| with_reducible rfl)))) then continue
    if (← tryTactic (evalTactic (← `(tactic| omega)))) then continue
    if fuel == 0 then
      left := left ++ (← getGoals)
      continue
    match ← settleOne with
    | some settled =>
      for (g, fact) in settled do
        setGoals [g]
        if let some h := fact then
          let _ ← tryTactic (rewriteWith h)
        denote step (fuel - 1)
        left := left ++ (← getGoals)
    | none => left := left ++ (← getGoals)
  setGoals left.toList

/-- `core_denote [d, ...]` proves a goal about `Core.eval`, unfolding the
library's definitions and the program's own, `d, ...`. -/
syntax (name := coreDenote) "core_denote" (" [" ident,* "]")? : tactic

elab_rules : tactic
  | `(tactic| core_denote $[[$ids,*]]?) => do
    let ids : Array Ident := (ids.map (·.getElems)).getD #[]
    let lemmas : Array (TSyntax ``Lean.Parser.Tactic.simpLemma) ← ids.mapM fun i => `(Lean.Parser.Tactic.simpLemma| $i:ident)
    denote (evalTactic (← `(tactic| simp [core_eval, $lemmas,*]))) 200

end UltrastateGraph.Core
