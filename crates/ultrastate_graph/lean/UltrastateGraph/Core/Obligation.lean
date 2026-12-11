-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Vc
import UltrastateGraph.Core.Uses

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

/-- What a call of function `fn` of `p` is evaluated in. -/
def Prog.ctx (p : Prog) (fn : String) : Ctx := { prog := p, fns := fun _ => none, fn }

/-- Whether a call of `fn` takes `state`, `event` and `args` as inputs: a
state its record admits, an event of the event's type, and one argument of
its type for each parameter. -/
def Prog.isInput (p : Prog) (fn : String) (state event : Val) (args : List Val) : Bool :=
  (p.ctx fn).conforms (.record p.state) state && (p.ctx fn).conforms (.enum p.event) event &&
    match p.fn? fn with
    | some f => f.params.length == args.length && (f.params.zip args).all fun ((_, t), a) => (p.ctx fn).conforms t a
    | none => false

/-- Function `fn` of `p` is obliged: on every input, `Core.eval` ends
without a fault. -/
def Prog.Obliged (p : Prog) (fn : String) : Prop :=
  ∀ state event args, p.isInput fn state event args = true → ∃ o, eval p fn state event args = .ok o

/-- Every function of `p` is obliged. -/
def Prog.Obligations (p : Prog) : Prop :=
  ∀ f ∈ p.fns, p.Obliged f.name

/-! ### A value of a type, taken apart one level -/

section Elim

variable (c : Ctx) (n : Nat) (v : Val)

/-- A value of `bool`. -/
theorem conformsN_bool : c.conformsN (n + 1) .bool v = true ↔ ∃ b, v = .bool b := by
  cases v <;> simp [Ctx.conformsN] <;>
    first
    | exact ⟨fun h => ⟨_, _, ⟨rfl, rfl⟩, h⟩, fun ⟨_, _, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact h⟩
    | exact ⟨fun h => ⟨_, ⟨h.1.1.symm, rfl⟩, h.1.2, h.2⟩, fun ⟨_, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact ⟨⟨rfl, h.1⟩, h.2⟩⟩
    | skip
/-- A value of an integer type. -/
theorem conformsN_int (r : Rep) : c.conformsN (n + 1) (.int r) v = true ↔ ∃ x, v = .int x r ∧ r.holds x = true := by
  cases v <;> simp [Ctx.conformsN]
  constructor
  · rintro ⟨rfl, h⟩; exact ⟨_, ⟨rfl, rfl⟩, h⟩
  · rintro ⟨_, ⟨rfl, rfl⟩, h⟩; exact ⟨rfl, h⟩
/-- A value of a domain. -/
theorem conformsN_dom (d : String) : c.conformsN (n + 1) (.dom d) v = true ↔
    ∃ x r, v = .int x r ∧ (match c.prog.domain? d with
      | some dom => dom.rep? == some r && dom.mem x
      | none => false) = true := by
  cases v <;> simp [Ctx.conformsN] <;>
    first
    | exact ⟨fun h => ⟨_, _, ⟨rfl, rfl⟩, h⟩, fun ⟨_, _, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact h⟩
    | exact ⟨fun h => ⟨_, ⟨h.1.1.symm, rfl⟩, h.1.2, h.2⟩, fun ⟨_, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact ⟨⟨rfl, h.1⟩, h.2⟩⟩
    | skip
/-- A value of a record. -/
theorem conformsN_record (name : String) : c.conformsN (n + 1) (.record name) v = true ↔
    ∃ vs, v = .record name vs ∧ (match c.prog.record? name with
      | some decl =>
        decl.fields.length == vs.length &&
          ((decl.fields.filter (!decl.isGhost ·.1)).zip (decl.visibleOf decl.fields vs)).all
            (fun (f, v) => c.conformsN n f.2 v) &&
          decl.rel.eval (Ctx.relEnv decl vs)
      | none => false) = true := by
  cases v <;> simp only [Ctx.conformsN, reduceCtorEq, false_and, exists_false, Bool.false_eq_true, Val.record.injEq]
  rename_i name' vs
  cases hr : c.prog.record? name with
  | none => simp
  | some decl =>
    simp only [Bool.and_eq_true, beq_iff_eq]
    constructor
    · rintro ⟨⟨⟨rfl, h1⟩, h2⟩, h3⟩; exact ⟨vs, ⟨rfl, rfl⟩, ⟨h1, h2⟩, h3⟩
    · rintro ⟨_, ⟨rfl, rfl⟩, ⟨h1, h2⟩, h3⟩; exact ⟨⟨⟨rfl, h1⟩, h2⟩, h3⟩
/-- A value of an array. -/
theorem conformsN_arr (t : Ty) (len : Nat) : c.conformsN (n + 1) (.arr t len) v = true ↔
    ∃ vs, v = .arr vs ∧ vs.length = len ∧ vs.all (c.conformsN n t) = true := by
  cases v <;> simp [Ctx.conformsN] <;>
    first
    | exact ⟨fun h => ⟨_, _, ⟨rfl, rfl⟩, h⟩, fun ⟨_, _, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact h⟩
    | exact ⟨fun h => ⟨_, ⟨h.1.1.symm, rfl⟩, h.1.2, h.2⟩, fun ⟨_, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact ⟨⟨rfl, h.1⟩, h.2⟩⟩
    | skip
/-- A value of a sequence. -/
theorem conformsN_seq (t : Ty) (cap : Nat) : c.conformsN (n + 1) (.seq t cap) v = true ↔
    ∃ vs, v = .seq cap vs ∧ vs.length ≤ cap ∧ vs.all (c.conformsN n t) = true := by
  cases v <;> simp [Ctx.conformsN] <;>
    first
    | exact ⟨fun h => ⟨_, _, ⟨rfl, rfl⟩, h⟩, fun ⟨_, _, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact h⟩
    | exact ⟨fun h => ⟨_, ⟨h.1.1.symm, rfl⟩, h.1.2, h.2⟩, fun ⟨_, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact ⟨⟨rfl, h.1⟩, h.2⟩⟩
    | skip
/-- A value of an option. -/
theorem conformsN_opt (t : Ty) : c.conformsN (n + 1) (.opt t) v = true ↔
    v = .opt none ∨ ∃ w, v = .opt (some w) ∧ c.conformsN n t w = true := by
  cases v with
  | opt o => cases o <;> simp [Ctx.conformsN]
  | _ => simp [Ctx.conformsN]
/-- A value of an enumeration. -/
theorem conformsN_enum (e : String) : c.conformsN (n + 1) (.enum e) v = true ↔
    ∃ name vs, v = .variant name vs ∧ (match c.prog.enum? e with
      | some decl =>
        match decl.variants.find? (·.name == name) with
        | some var => var.fields.length == vs.length && (var.fields.zip vs).all (fun (f, v) => c.conformsN n f.2 v)
        | none => false
      | none => false) = true := by
  cases v <;> simp [Ctx.conformsN] <;>
    first
    | exact ⟨fun h => ⟨_, _, ⟨rfl, rfl⟩, h⟩, fun ⟨_, _, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact h⟩
    | exact ⟨fun h => ⟨_, ⟨h.1.1.symm, rfl⟩, h.1.2, h.2⟩, fun ⟨_, ⟨h1, h2⟩, h⟩ => by subst h1; subst h2; exact ⟨⟨rfl, h.1⟩, h.2⟩⟩
    | skip
end Elim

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
left about the inputs' parts. -/
def keepFacts : TacticM Unit := do
  let mut left := #[]
  for g in ← getGoals do
    let mut g := g
    for d in ((← g.getDecl).lctx.decls.toArray.filterMap id).reverse do
      if d.isImplementationDetail then continue
      let prop ← g.withContext (isProp d.type)
      if prop && !(← g.withContext (isFact d.type)) &&
          (isInputHyp d || d.userName.isInaccessibleUserName || d.userName.hasMacroScopes) then
        try g ← g.clear d.fvarId catch _ => pure ()
    left := left.push g
  setGoals left.toList

/-- `core_inputs [d, ...]` takes the hypotheses tagged `core_in` apart
into the inputs' fields, unfolding `d, ...` (the program and its parts),
and keeps only the facts about the fields. -/
syntax (name := coreInputs) "core_inputs" (num)? (" [" ident,* "]")? : tactic

elab_rules : tactic
  | `(tactic| core_inputs $[$k]? $[[$ids,*]]?) => do
    let ids : Array Ident := (ids.map (·.getElems)).getD #[]
    let names ← ids.mapM fun i => realizeGlobalConstNoOverloadWithInfo i
    let ctx ← inputContext names #[``Ctx.conforms, ``Ctx.depth, ``Ty.depth, ``Prog.ctx, ``Prog.fn?,
      ``Prog.record?, ``Prog.domain?, ``Prog.enum?, ``conformsN_bool, ``conformsN_int,
      ``conformsN_dom, ``conformsN_record, ``conformsN_arr, ``conformsN_seq,
      ``conformsN_opt, ``conformsN_enum,
      ``RecDecl.visibleOf, ``RecDecl.isGhost, ``Domain.mem, ``Domain.rep?, ``Rep.narrowest, ``Rep.holds,
      ``Rep.min, ``Rep.max, ``Rep.unsigned, ``Rep.bits, ``Pred.eval, ``Term.eval, ``Cmp.eval, ``Ctx.relEnv,
      ``Bool.and_eq_true, ``beq_iff_eq, ``decide_eq_true_eq]
    destructInputs ctx ((k.map (·.getNat)).getD 64)
    keepFacts

/-- `core_obligation [d, ...]` proves `p.Obliged fn`: the inputs taken apart
by `core_inputs`, the event only if the function reads it, then `core_vc`
under the postcondition `True`. -/
syntax (name := coreObligation) "core_obligation" " [" ident,* "]" : tactic

elab_rules : tactic
  | `(tactic| core_obligation [$ids,*]) => do
    let goal ← getMainGoal
    let t ← whnfR (← instantiateMVars (← goal.getType))
    let (p, fn) ← match t.getAppFnArgs with
      | (``Prog.Obliged, #[p, fn]) => pure (p, fn)
      | _ => throwError "core_obligation: the goal is no `Prog.Obliged p fn`"
    let reads ← unsafe evalExpr Bool (mkConst ``Bool) (← mkAppM ``Prog.readsEvent #[p, fn])
    evalTactic (← `(tactic| (
      intro state event args core_in_all
      have core_in_copy := core_in_all
      simp only [Prog.isInput, Bool.and_eq_true] at core_in_all core_in_copy
      obtain ⟨⟨hs, he⟩, _⟩ := core_in_all
      obtain ⟨⟨core_in_s, core_in_e⟩, core_in_a⟩ := core_in_copy)))
    unless reads do evalTactic (← `(tactic| clear core_in_e))
    evalTactic (← `(tactic| core_inputs [$ids,*]))
    -- Each case in turn; the first that fails is the refusal.
    for g in ← getGoals do
      setGoals [g]
      evalTactic (← `(tactic| core_vc [$ids,*]))
      -- A fault is refused by `core_vc` where it arises; what is left is
      -- the state at an action's end, held to its record (G3.5).
      for left in ← getGoals do
        left.withContext do
          throwError m!"core_obligation: obligation G3.5, every value assigned to a domain or a record in it, unproved in function {fn}: the state at the action's end needs{indentExpr (← instantiateMVars (← left.getType))}"

end UltrastateGraph.Core
