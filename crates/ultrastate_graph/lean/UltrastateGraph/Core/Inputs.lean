-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import Lean
import UltrastateGraph.Core.Obliged

/-!
`core_inputs`: hypotheses that values are of their types, taken apart into
the values' fields, each integer with its domain's bounds, each sequence
by its length and each enumeration by its variant; only the facts about
the fields kept.
-/

namespace UltrastateGraph.Core

open Lean Meta Elab Tactic

/-- A hypothesis about inputs that `core_inputs` takes apart. -/
def inputTag : Name := `core_in

/-- Whether a hypothesis is one `core_inputs` takes apart. -/
def isInputHyp (d : LocalDecl) : Bool :=
  d.userName.eraseMacroScopes.toString.startsWith inputTag.toString

/-- A free variable of type `Val`, or else of type `List Val`, that a
hypothesis about inputs still names: what is cased next. -/
def heldBack (hyps : Array LocalDecl) : MetaM (Option FVarId) := do
  let mut lists : Option FVarId := none
  for d in hyps do
    let ty ← instantiateMVars d.type
    let st := Lean.collectFVars {} ty
    for x in st.fvarIds do
      let t ← whnfR (← inferType (mkFVar x))
      if t.isConstOf ``Val then return some x
      if lists.isNone && t.isAppOfArity ``List 1 && t.appArg!.isConstOf ``Val then lists := some x
  return lists

/-- A simp context for inputs: the default set, the lemmas and
definitions named, and the declarations to unfold, a program kept folded behind an
equation for each of its fields. -/
def inputContext (unfold : Array Name) (extra : Array Name) : TacticM Simp.Context := withMainContext do
  let mut thms ← getSimpTheorems
  for n in unfold do
    let info ← getConstInfo n
    if info.type.isConstOf ``Prog then
      for field in [``Prog.domains, ``Prog.records, ``Prog.enums, ``Prog.state, ``Prog.event,
                    ``Prog.output, ``Prog.outbox, ``Prog.fns] do
        let lhs := mkApp (mkConst field) (mkConst n (info.levelParams.map mkLevelParam))
        let eq ← mkEq lhs (← whnfD lhs)
        thms ← thms.add (.other (field ++ n)) #[] (← mkExpectedTypeHint (← mkEqRefl lhs) eq)
    else
      thms ← thms.addDeclToUnfold n
  for n in extra do
    thms ← if (← getConstInfo n).isDefinition then thms.addDeclToUnfold n else thms.addConst n
  -- `all` and `any` stay until their list is known, then compute element by
  -- element.
  thms := thms.eraseCore (.decl ``List.all_eq_true)
  thms := thms.eraseCore (.decl ``List.any_eq_true)
  Simp.mkContext (simpTheorems := #[thms]) (congrTheorems := ← getSimpCongrTheorems)

/-- The input hypotheses of a goal, simplified by `ctx`; none if one
became `False`. -/
def simpInputs (ctx : Simp.Context) (g : MVarId) : TacticM (Option MVarId) := g.withContext do
  let hyps := (← g.getDecl).lctx.decls.toArray.filterMap id |>.filter isInputHyp
  try
    match (← simpGoal g ctx #[← Simp.getSimprocs] (simplifyTarget := false)
        (fvarIdsToSimp := hyps.map (·.fvarId))).1 with
    | none => return none
    | some (_, g) => return some g
  catch _ => return some g

/-- A proof of `False` from `h : ∀ xs, e₁ → … → eₙ → False` (`¬ eₙ` as the
last premise counts as `eₙ → False`), each premise `eᵢ` an equation whose
sides unify, the unification choosing `xs`. Such a hypothesis is what a
`match`'s fallback case states once its discriminant is computed and
matches an earlier pattern after all. -/
def refuteByInstance? (h : LocalDecl) : MetaM (Option Lean.Expr) := withNewMCtxDepth do
  let (ms, _, body) ← forallMetaTelescopeReducing h.type
  if ms.isEmpty || !(← whnfR body).isConstOf ``False then return none
  for m in ms do
    if ← m.mvarId!.isAssigned then continue
    let ty ← instantiateMVars (← inferType m)
    let some (_, a, b) := ty.eq? | continue
    unless ← isDefEq a b do return none
    m.mvarId!.assign (← mkEqRefl a)
  let pf ← instantiateMVars (mkAppN h.toExpr ms)
  if pf.hasMVar then return none
  return some pf

/-- Closes `g` if a hypothesis about inputs is refuted by `refuteByInstance?`;
whether it did. -/
def refuteInputs (g : MVarId) : MetaM Bool := g.withContext do
  for d in (← g.getDecl).lctx.decls.toArray.filterMap id |>.filter isInputHyp do
    if let some pf ← refuteByInstance? d then
      g.assign (← mkFalseElim (← g.getType) pf)
      return true
  return false

/-- Takes the hypotheses about inputs apart, goal by goal, at most `fuel`
cases deep: each simplified by `ctx`, each conjunction and existential
split, each equation of a variable substituted, and then each value or
list a hypothesis still names cased; cases that contradict a hypothesis
close. -/
partial def destructInputs (ctx : Simp.Context) (fuel : Nat) : TacticM Unit := do
  let mut left : Array MVarId := #[]
  for g in ← getGoals do
    let some g ← simpInputs ctx g | continue
    setGoals [g]
    let mut g := g
    -- Conjunctions and existentials split, keeping the tag, and equations
    -- of a variable substituted.
    let mut split := true
    while split do
      split := false
      let hyps ← g.withContext do
        return (← g.getDecl).lctx.decls.toArray.filterMap id |>.filter isInputHyp
      for d in hyps do
        let ty ← g.withContext (instantiateMVars d.type)
        if ty.isAppOfArity ``And 2 || ty.isAppOfArity ``Exists 2 then
          let gs ← g.cases d.fvarId
          if let #[s] := gs then
            g := s.mvarId
            for f in s.fields do
              if let .fvar id := f then
                let prop ← g.withContext do isProp (← inferType f)
                if prop then
                  g ← g.rename id (← mkFreshUserName inputTag)
            split := true
          break
    setGoals [g]
    let _ ← tryTactic (evalTactic (← `(tactic| subst_vars)))
    let _ ← tryTactic (evalTactic (← `(tactic| contradiction)))
    if (← getGoals).isEmpty then continue
    let g' ← getMainGoal
    if ← refuteInputs g' then continue
    if fuel == 0 then
      left := left.push g'
      continue
    -- An `if` or a `match` in a hypothesis split first: it names a variant
    -- or a case.
    let inputs ← g'.withContext do
      return (← g'.getDecl).lctx.decls.toArray.filterMap id |>.filter isInputHyp
    let mut splitGoals : Option (List MVarId) := none
    let before := ((← g'.getDecl).lctx.decls.toArray.filterMap id).map (·.fvarId)
    for d in inputs do
      setGoals [g']
      if ← tryTactic (evalTactic (← `(tactic| split at $(mkIdent d.userName):ident))) then
        -- What the split assumes is about the inputs too.
        let mut gs := #[]
        for s in ← getGoals do
          let mut s := s
          for e in (← s.getDecl).lctx.decls.toArray.filterMap id do
            if !before.contains e.fvarId && !e.isImplementationDetail &&
                (← s.withContext (isProp e.type)) then
              s ← s.rename e.fvarId (← mkFreshUserName inputTag)
          gs := gs.push s
        splitGoals := some gs.toList
        break
    if let some gs := splitGoals then
      setGoals gs
      destructInputs ctx (fuel - 1)
      left := left ++ (← getGoals)
      continue
    let held ← g'.withContext (heldBack inputs)
    match held with
    | none => left := left.push g'
    | some x =>
      let gs ← g'.cases x
      setGoals (gs.map (·.mvarId)).toList
      destructInputs ctx (fuel - 1)
      left := left ++ (← getGoals)
  setGoals left.toList

/-- Whether a proposition is a fact about integers or booleans that
`omega` or `decide` may use: a comparison of integers, or a boolean equal
to a constant. -/
def isFact (t : Lean.Expr) : MetaM Bool := do
  let t ← instantiateMVars t
  let t := if t.isAppOfArity ``Not 1 then t.appArg! else t
  match t.getAppFnArgs with
  | (``LE.le, #[ty, _, _, _]) | (``LT.lt, #[ty, _, _, _]) => return ty.isConstOf ``Int
  | (``Eq, #[ty, _, _]) => return ty.isConstOf ``Int || ty.isConstOf ``Bool
  | _ => return false

/-- Each goal with only the facts about its inputs kept: the hypotheses
tagged `core_in` that are no `isFact` cleared, and the equations a split
left about the inputs' parts; those named `core_ok…` kept whole. -/
def keepFacts : TacticM Unit := do
  let mut left := #[]
  for g in ← getGoals do
    let mut g := g
    for d in ((← g.getDecl).lctx.decls.toArray.filterMap id).reverse do
      if d.isImplementationDetail then continue
      let prop ← g.withContext (isProp d.type)
      let kept := d.userName.eraseMacroScopes.toString.startsWith "core_ok"
      if prop && !kept && !(← g.withContext (isFact d.type)) &&
          (isInputHyp d || d.userName.isInaccessibleUserName || d.userName.hasMacroScopes) then
        try g ← g.clear d.fvarId catch _ => pure ()
    left := left.push g
  setGoals left.toList

/-- The simp context `core_inputs` takes inputs apart with, unfolding
`names`. -/
def inputsContext (names : Array Name) : TacticM Simp.Context :=
  inputContext names #[``Ctx.conforms, ``Ctx.depth, ``Ty.depth, ``Prog.ctx, ``Prog.fn?,
    ``Prog.record?, ``Prog.domain?, ``Prog.enum?, ``conformsN_bool, ``conformsN_int,
    ``conformsN_dom, ``conformsN_record, ``conformsN_arr, ``conformsN_seq,
    ``conformsN_opt, ``conformsN_enum,
    ``RecDecl.visibleOf, ``RecDecl.isGhost, ``Domain.mem, ``Domain.rep?, ``Rep.narrowest, ``Rep.holds,
    ``Rep.min, ``Rep.max, ``Rep.unsigned, ``Rep.bits, ``Pred.eval, ``Term.eval, ``Cmp.eval, ``Ctx.relEnv,
    ``Bool.and_eq_true, ``beq_iff_eq, ``decide_eq_true_eq]

/-- `core_inputs [d, ...]` takes the hypotheses tagged `core_in` apart
into the inputs' fields, unfolding `d, ...` (the program and its parts),
and keeps only the facts about the fields. -/
syntax (name := coreInputs) "core_inputs" (num)? (" [" ident,* "]")? : tactic

elab_rules : tactic
  | `(tactic| core_inputs $[$k]? $[[$ids,*]]?) => do
    let ids : Array Ident := (ids.map (·.getElems)).getD #[]
    let names ← ids.mapM fun i => realizeGlobalConstNoOverloadWithInfo i
    destructInputs (← inputsContext names) ((k.map (·.getNat)).getD 64)
    keepFacts

end UltrastateGraph.Core
