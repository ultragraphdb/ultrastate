-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Logic
import UltrastateGraph.Core.Call
import UltrastateGraph.Core.Inputs
import UltrastateGraph.Core.Denote

/-!
`core_vc`, the verification-condition generator: proves a goal about
`Core.eval` by the rules of `Logic`, one statement at a time.

For each statement it simplifies only what the rule needs (the step's
environment after, a condition's value, a callee's meaning) and applies the
rule. An `if` left in what it simplified is a condition an operation needs:
proved or refuted by `omega` from the hypotheses, it becomes a hypothesis;
otherwise the goal splits on it. A goal of another kind (a value's type, a
function's postcondition) is left to `core_denote`'s loop.
-/

namespace UltrastateGraph.Core

open Lean Meta Elab Tactic

/-- The declarations to unfold besides `core_eval`, set by `core_vc`. -/
structure VcCfg where
  unfold : Array Name

/-- What a fault breaks, for a refusal: the obligation of G3 and the
function, when the computed value is a fault written out in full. -/
def faultMessage (what : String) (v : Lean.Expr) : MetaM MessageData := do
  let v ← instantiateMVars v
  if v.isAppOfArity ``Except.error 3 && !v.appArg!.hasFVar && !v.appArg!.hasMVar then
    try
      let f ← unsafe evalExpr Fault (mkConst ``Fault) v.appArg!
      return m!"core_vc: obligation {f.obligation} unproved in function `{f.fn}`: {what} faults where the hypotheses hold"
    catch _ => pure ()
  return m!"core_vc: {what} faults: {v}"

/-- A simp context: the default set, `core_eval`, the declarations to
unfold, and the goal's hypotheses; with `keepRuns`, a function's meaning
`Fn.sem` stays folded. -/
def vcContext (cfg : VcCfg) (keepRuns : Bool := false) : TacticM Simp.Context := withMainContext do
  let mut thms ← getSimpTheorems
  for n in cfg.unfold do
    -- A program stays folded: each of its fields is given by an equation,
    -- so a lookup unfolds only the field it reads.
    let info ← getConstInfo n
    if info.type.isConstOf ``Prog then
      for field in [``Prog.domains, ``Prog.records, ``Prog.enums, ``Prog.state, ``Prog.event,
                    ``Prog.output, ``Prog.outbox, ``Prog.fns] do
        let lhs := mkApp (mkConst field) (mkConst n (info.levelParams.map mkLevelParam))
        let eq ← mkEq lhs (← whnfD lhs)
        thms ← thms.add (.other (field ++ n)) #[] (← mkExpectedTypeHint (← mkEqRefl lhs) eq)
    else
      thms ← thms.addDeclToUnfold n
  for h in ← getLCtx do
    if !h.isImplementationDetail && (← isProp h.type) then
      thms ← thms.add (.fvar h.fvarId) #[] h.toExpr
  let some ext ← getSimpExtension? `core_eval | throwError "core_vc: no simp set `core_eval`"
  let mut eval ← ext.getTheorems
  if keepRuns then eval := eval.eraseCore (.decl ``Fn.sem)
  Simp.mkContext (simpTheorems := #[thms, eval]) (congrTheorems := ← getSimpCongrTheorems)

/-- What simplifying a term gave. -/
inductive Computed where
  /-- Its normal form, and a proof that the term equals it. -/
  | value (e proof : Lean.Expr)
  /-- The main goal changed: a condition became a hypothesis, or the goal
  split on it. -/
  | settled

/-- Settles one condition named in `t`, as `settleIn` does, and rewrites
it in each goal that results with the hypothesis that settles it, where
one does. Whether a condition was settled. -/
def settleRewrite (t : Lean.Expr) : TacticM Bool := do
  match ← settleIn t with
  | some settled =>
    let mut goals := #[]
    for (g, fact) in settled do
      setGoals [g]
      if let some h := fact then
        let _ ← tryTactic (rewriteWith h)
      goals := goals ++ (← getGoals)
    setGoals goals.toList
    return true
  | none => return false

/-- The value `v` of a computed `Except.ok v`. -/
def okValue? (e : Lean.Expr) : Option Lean.Expr :=
  if e.isAppOfArity ``Except.ok 3 then some (e.getArg! 2) else none

/-- A proof of `(p.ctx a).conforms t v = true` from a hypothesis of the
same conformance in a call of another function, if there is one. -/
def conformsFromHyp (goal : Lean.Expr) : MetaM (Option Lean.Expr) := do
  let some (_, lhs, _) := goal.eq? | return none
  unless lhs.isAppOfArity ``Ctx.conforms 3 do return none
  let c := lhs.getArg! 0
  unless c.isAppOfArity ``Prog.ctx 2 do return none
  for d in ← getLCtx do
    if d.isImplementationDetail then continue
    let ty ← instantiateMVars d.type
    let some (_, l, _) := ty.eq? | continue
    unless l.isAppOfArity ``Ctx.conforms 3 && (l.getArg! 0).isAppOfArity ``Prog.ctx 2 do continue
    if (← isDefEq (l.getArg! 1) (lhs.getArg! 1)) && (← isDefEq (l.getArg! 2) (lhs.getArg! 2)) then
      let eq ← mkAppM ``Prog.ctx_conforms
        #[c.getArg! 0, c.getArg! 1, (l.getArg! 0).getArg! 1, lhs.getArg! 1, lhs.getArg! 2]
      return some (← mkEqTrans eq d.toExpr)
  return none

/-- A run of a function that a hypothesis proves obliged, in `t`, on an
environment that has emitted nothing: its value obtained by `call_value`,
taken apart as an input, and the run's result made a hypothesis, so that
the callee is not run again. Whether a run was found. -/
def callStep (cfg : VcCfg) (t : Lean.Expr) : TacticM Bool := withMainContext do
  let some run := t.find? fun x => x.isAppOfArity ``Fn.sem 5 | return false
  let args := run.getAppArgs
  let (p, before, f, env, vs) := (args[0]!, args[1]!, args[2]!, args[3]!, args[4]!)
  let env ← whnfR env
  unless env.isAppOfArity ``Env.mk 4 do return false
  unless (← whnfR (env.getArg! 3)).isAppOfArity ``List.nil 1 do return false
  let name ← whnfD (← mkAppM ``Fn.name #[f])
  let res ← whnfD (← mkAppM ``Fn.result #[f])
  unless res.isAppOfArity ``Option.some 2 do return false
  let te ← whnfD res.appArg!
  unless te.isAppOfArity ``Prod.mk 4 do return false
  let mut hob? := none
  for d in ← getLCtx do
    if d.isImplementationDetail then continue
    let ty ← instantiateMVars d.type
    if ty.isAppOfArity ``Prog.Obliged 2 then
      if (← isDefEq (ty.getArg! 0) p) && (← isDefEq (ty.getArg! 1) name) then
        hob? := some d.toExpr
  let some hob := hob? | return false
  let (st, ev, locals) := (env.getArg! 0, env.getArg! 1, env.getArg! 2)
  -- The callee is the program's function of its name.
  let ht ← mkFreshExprMVar (← mkEq (← mkAppM ``Prog.table #[p, ← mkAppM ``Fn.name #[f]])
    (← mkAppM ``Option.some #[← mkAppM ``Fn.sem #[p, before, f]]))
  ht.mvarId!.refl
  -- Its inputs are of their types.
  let hin ← mkFreshExprMVar (← mkEq (← mkAppM ``Prog.isInput #[p, name, st, ev, vs]) (mkConst ``Bool.true))
  let gs ← Tactic.run hin.mvarId! do
    evalTactic (← `(tactic| simp only [Prog.isInput, Bool.and_eq_true]))
    evalTactic (← `(tactic| refine ⟨⟨?_, ?_⟩, ?_⟩))
    let lemmas : Array (TSyntax ``Lean.Parser.Tactic.simpLemma) ←
      cfg.unfold.mapM fun n => `(Lean.Parser.Tactic.simpLemma| $(mkIdent n):ident)
    let mut left := #[]
    for g in ← getGoals do
      setGoals [g]
      if let some pf ← g.withContext (conformsFromHyp (← instantiateMVars (← g.getType))) then
        g.assign pf
        continue
      denote (evalTactic (← `(tactic| simp [core_eval, Prog.ctx, Prog.fn?, $lemmas,*]))) 50
      left := left ++ (← getGoals)
    setGoals left.toList
  unless gs.isEmpty do return false
  let hr ← mkExpectedTypeHint (← mkEqRefl res) (← mkEq (← mkAppM ``Fn.result #[f]) res)
  let pf ← mkAppOptM ``call_value #[p, before, f, st, ev, locals, vs, te.getArg! 2, te.getArg! 3,
    hob, ht, hin, hr]
  let g ← getMainGoal
  let g ← g.assert `core_call_pf (← inferType pf) pf
  let (_, g) ← g.intro1P
  setGoals [g]
  let (hpf, v, hrun, hv) := (mkIdent `core_call_pf, mkIdent `core_call_v, mkIdent `core_call, mkIdent `core_in_call)
  evalTactic (← `(tactic| obtain ⟨_, $v:ident, $hrun:ident, $hv:ident⟩ := $hpf:ident))
  destructInputs (← inputsContext cfg.unfold) 64
  keepFacts
  return true

/-- `e` simplified in the main goal's context. Before it is returned, each
`if` left in it whose condition names no bound variable is settled. When a
hypothesis proves a function obliged, a run of a function (`Fn.sem` applied
to an environment and arguments) stays folded first: a run of an obliged
function is taken from its obligation by `callStep`, and any other run is
unfolded after. -/
def compute (cfg : VcCfg) (e : Lean.Expr) : TacticM Computed := withMainContext do
  let obliged ← (← getLCtx).anyM fun d => do
    return !d.isImplementationDetail && (← instantiateMVars d.type).isAppOfArity ``Prog.Obliged 2
  let (r, _) ← Lean.Meta.simp e (← vcContext cfg obliged) #[← Simp.getSimprocs]
  -- The proof's type, stated as `e = r.expr` for the term passed in: simp's
  -- own may name a form of `e` it reduced first.
  let mut proof ← mkExpectedTypeHint (← r.getProof) (← mkEq e r.expr)
  let mut v := r.expr
  if !(closedConds v).isEmpty then
    if ← settleRewrite v then return .settled
  if obliged && (okValue? v).isNone && !v.isAppOf ``Except.error then
    if ← callStep cfg v then return .settled
  if obliged && (v.find? fun x => x.isAppOf ``Fn.sem && x.getAppNumArgs ≥ 5).isSome then
    let (r', _) ← Lean.Meta.simp v (← vcContext cfg) #[← Simp.getSimprocs]
    proof ← mkEqTrans proof (← mkExpectedTypeHint (← r'.getProof) (← mkEq v r'.expr))
    v := r'.expr
    if !(closedConds v).isEmpty then
      if ← settleRewrite v then return .settled
  -- A value held back by a boolean known only as a variable: the goal splits
  -- on it, and each case has it replaced by its value.
  if (okValue? v).isNone && !v.isAppOf ``Except.error then
    if let some b := v.find? fun x =>
        x.isAppOfArity ``Val.bool 1 && x.appArg!.isFVar then
      let gs ← (← getMainGoal).cases b.appArg!.fvarId!
      replaceMainGoal (gs.map (·.mvarId)).toList
      return .settled
  return .value v proof

/-- The value `v` of a computed `Option.some v`. -/
def someValue? (e : Lean.Expr) : Option Lean.Expr :=
  if e.isAppOfArity ``Option.some 2 then some (e.getArg! 1) else none

/-- Applies `rule` to the main goal, and closes those of its hypotheses
that `proofs` prove, in order, each matched by its type; the hypotheses
left become the main goals. -/
def applyWith (rule : Name) (proofs : Array Lean.Expr) : TacticM Unit := do
  let g ← getMainGoal
  let gs ← g.apply (← mkConstWithFreshMVarLevels rule)
  let mut rest := #[]
  let mut ps := proofs.toList
  for h in gs do
    if let p :: more := ps then
      if ← isDefEq (← h.getType) (← inferType p) then
        h.assign p
        ps := more
        continue
    rest := rest.push h
  unless ps.isEmpty do throwError "core_vc: rule {rule} takes no hypothesis proved by {ps}"
  replaceMainGoal (← rest.filterM fun h => return !(← h.isAssigned)).toList

/-- One rule applied to the main goal, or one condition settled; whether
the goal changed. -/
def vcStep (cfg : VcCfg) : TacticM Bool := withMainContext do
  let g ← getMainGoal
  let t ← whnfR (← instantiateMVars (← g.getType))
  match t.getAppFn.constName?, t.getAppArgs with
  | some ``Runs, #[c, env, ss, _] =>
    -- A branch chosen by a condition not yet settled.
    let ssR ← whnfR ss
    if ssR.isAppOfArity ``ite 5 then
      if (closedConds ssR).isEmpty then return false
      return ← settleRewrite ssR
    let ss ← whnfD ssR
    if ss.isAppOfArity ``List.nil 1 then
      applyWith ``Runs.nil #[]
      return true
    unless ss.isAppOfArity ``List.cons 3 do return false
    let s ← whnfD (ss.getArg! 1)
    match s.getAppFn.constName? with
    | some ``Stmt.ite =>
      match ← compute cfg (← mkAppM ``evalE #[c, env, s.getArg! 0]) with
      | .settled => return true
      | .value v pf =>
        unless (okValue? v).isSome do throwError (← faultMessage "a condition" v)
        applyWith ``Runs.ite #[pf]
        return true
    | some ``Stmt.for_ =>
      match ← compute cfg (← mkAppM ``Prog.domain? #[← mkAppM ``Ctx.prog #[c], s.getArg! 1]) with
      | .settled => return true
      | .value dv hd =>
        let some dom := someValue? dv | throwError "core_vc: no domain {s.getArg! 1}"
        match ← compute cfg (← mkAppM ``Domain.rep? #[dom]) with
        | .settled => return true
        | .value _ hr =>
          applyWith ``Runs.for_ #[hd, hr]
          return true
    | some ``Stmt.match_ =>
      match ← compute cfg (← mkAppM ``evalE #[c, env, s.getArg! 0]) with
      | .settled => return true
      | .value v pf =>
        unless (okValue? v).isSome do throwError (← faultMessage "a match's value" v)
        applyWith ``Runs.match_ #[pf]
        return true
    | some ``Stmt.call =>
      match ← compute cfg (← mkAppM ``evalEs #[c, env, s.getArg! 1]) with
      | .settled => return true
      | .value vs hvs =>
        unless (okValue? vs).isSome do throwError (← faultMessage "an argument" vs)
        match ← compute cfg (← mkAppM ``Ctx.sem? #[c, s.getArg! 0]) with
        | .settled => return true
        | .value _ hf =>
          applyWith ``Runs.call #[hvs, hf]
          return true
    | _ =>
      match ← compute cfg (← mkAppM ``step #[c, env, s]) with
      | .settled => return true
      | .value v pf =>
        unless (okValue? v).isSome do throwError (← faultMessage "a statement" v)
        applyWith ``Runs.next #[pf]
        return true
  | some ``Loops, #[c, n, r, body, xs, env, q] =>
    let xs ← whnfD xs
    if xs.isAppOfArity ``List.nil 1 then
      g.replaceTargetDefEq (mkApp q env).headBeta >>= fun g => replaceMainGoal [g]
      return true
    unless xs.isAppOfArity ``List.cons 3 do return false
    let unfolded ← unfoldDefinition? (mkAppN (mkConst ``Loops) #[c, n, r, body, xs, env, q])
    let some u := unfolded | return false
    replaceMainGoal [← g.replaceTargetDefEq (← whnfCore u)]
    return true
  | some ``Cases, #[_, _, _, _, _] =>
    let _ ← tryTactic (evalTactic (← `(tactic| simp only [Cases, armBinds, String.reduceEq, String.reduceBEq,
      ite_true, ite_false, Bool.false_eq_true, Option.map_some, List.zip_cons_cons,
      List.zip_nil_left, List.zip_nil_right, Env.bindAll, List.foldl_cons, List.foldl_nil, beq_self_eq_true,
      reduceCtorEq])))
    return true
  | some ``SemRuns, #[sem, env, args, _] =>
    let sem ← instantiateMVars sem
    unless sem.isAppOfArity ``Fn.sem 3 do return false
    let f := sem.getArg! 2
    -- The arguments bound, computed first: a condition settled here changes
    -- the goal, and the step starts again.
    let c ← mkAppM ``Ctx.mk #[sem.getArg! 0, sem.getArg! 1, ← mkAppM ``Fn.name #[f]]
    let start ← mkAppM ``Env.mk #[← mkAppM ``Env.state #[env], ← mkAppM ``Env.event #[env],
      ← mkAppOptM ``List.nil #[mkConst ``Local], ← mkAppM ``Env.out #[env]]
    match ← compute cfg (← mkAppM ``Ctx.bindParams #[c, start, ← mkAppM ``Fn.params #[f], args]) with
    | .settled => return true
    | .value bv hb =>
      unless (okValue? bv).isSome do throwError "core_vc: arguments that are no values of their types: {bv}"
      let gs ← g.apply (← mkConstWithFreshMVarLevels ``Fn.semRuns)
      let mut rest := #[]
      for h in gs do
        if ← h.isAssigned then continue
        let ty ← instantiateMVars (← h.getType)
        if let some (_, lhs, _) := ty.eq? then
          if lhs.isAppOf ``Ctx.bindParams then
            unless ← isDefEq (← inferType hb) ty do throwError "core_vc: arguments bound otherwise than computed"
            h.assign hb
            continue
        rest := rest.push h
      replaceMainGoal (← rest.filterM fun h => return !(← h.isAssigned)).toList
      return true
  | some ``And, #[_, _] =>
    applyWith ``And.intro #[]
    return true
  | some ``True, #[] =>
    applyWith ``True.intro #[]
    return true
  | some ``Returns, #[c, after, res, pr] =>
    let res ← whnfD res
    let unfolded ← unfoldDefinition? (mkAppN (mkConst ``Returns) #[c, after, res, pr])
    let some u := unfolded | return false
    replaceMainGoal [← g.replaceTargetDefEq (← whnfCore u)]
    return true
  | _, _ => return false

/-- `core_vc [d, ...]` proves a goal `eval … = .ok o`, or that some outcome
`o` has it, about `Core.eval` by the rules of the
program logic, unfolding the library's definitions and the program's own,
`d, ...`, only where a rule needs a value. -/
syntax (name := coreVc) "core_vc" (" [" ident,* "]")? : tactic

/-- Applies rules and settles conditions, goal by goal, until no rule
applies to any goal; then `core_denote`'s loop works what is left. -/
partial def vcLoop (cfg : VcCfg) (fuel : Nat) : TacticM Unit := do
  let mut left : Array MVarId := #[]
  for g in (← getGoals) do
    setGoals [g]
    if (← g.isAssigned) then continue
    -- A branch whose hypotheses contradict each other, up to reducible
    -- definitions, needs nothing more.
    if (← tryTactic (evalTactic (← `(tactic| with_reducible contradiction)))) then continue
    if fuel > 0 && (← vcStep cfg) then
      vcLoop cfg (fuel - 1)
    left := left ++ (← getGoals)
  setGoals left.toList

elab_rules : tactic
  | `(tactic| core_vc $[[$ids,*]]?) => do
    let ids : Array Ident := (ids.map (·.getElems)).getD #[]
    let names ← ids.mapM fun i => realizeGlobalConstNoOverloadWithInfo i
    let goal ← getMainGoal
    let t ← whnfR (← instantiateMVars (← goal.getType))
    -- `eval … = .ok o`, or `∃ o, eval … = .ok o` with the postcondition `True`.
    let (body, rule) := match t.getAppFnArgs with
      | (``Exists, #[_, .lam _ _ b _]) => (b, ``eval_ok)
      | _ => (t, ``eval_eq)
    if let some (_, lhs, _) := body.eq? then
      if lhs.isAppOf ``eval then
        let p := lhs.getArg! 0
        let fn := lhs.getArg! 1
        let gs ← goal.apply (← mkConstWithFreshMVarLevels rule)
        let cfg : VcCfg := { unfold := names }
        let mut rest := #[]
        for h in gs do
          let ty ← instantiateMVars (← h.getType)
          -- A state or an event known to conform by a hypothesis.
          if let some (_, l, _) := ty.eq? then
            if l.isAppOf ``Ctx.conforms then
              setGoals [h]
              if ← tryTactic (evalTactic (← `(tactic| assumption))) then continue
          if let some (_, l, _) := ty.eq? then
            if l.isAppOf ``Prog.table then
              setGoals [h]
              match ← compute cfg (← mkAppM ``Prog.table #[p, fn]) with
              | .settled => throwError "core_vc: the function's lookup split the goal"
              | .value _ pf =>
                unless ← isDefEq (← inferType pf) ty do throwError "core_vc: no function {fn}"
                h.assign pf
              continue
          rest := rest.push h
        setGoals rest.toList
    let cfg : VcCfg := { unfold := names }
    vcLoop cfg 10000
    let lemmas : Array (TSyntax ``Lean.Parser.Tactic.simpLemma) ←
      ids.mapM fun i => `(Lean.Parser.Tactic.simpLemma| $i:ident)
    denote (evalTactic (← `(tactic| simp [core_eval, $lemmas,*]))) 200

end UltrastateGraph.Core
