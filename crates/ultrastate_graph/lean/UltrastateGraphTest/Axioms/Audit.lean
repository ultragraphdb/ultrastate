-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import Lean

/-! The axiom audit `lake exe axioms` runs: every declaration of the named
libraries against Lean's three standard axioms. -/

namespace UltrastateGraphTest.Axioms.Audit

open Lean

/-- The axioms a declaration may depend on: `propext`, `Classical.choice`
and `Quot.sound`. -/
def standard : List Name := [``propext, ``Classical.choice, ``Quot.sound]

/-- The declarations of `env` imported from a module whose name has one of
`roots` as its first component, in name order. -/
def audited (env : Environment) (roots : List Name) : Array Name :=
  let names := env.constants.map₁.fold (init := #[]) fun acc n _ =>
    match env.getModuleIdxFor? n with
    | some i =>
      match env.header.moduleNames[i.toNat]? with
      | some m => if roots.contains m.getRoot then acc.push n else acc
      | none => acc
    | none => acc
  names.qsort Name.quickLt

/-- The axioms walked so far: each visited declaration's, and the current
declaration's. -/
structure Walk where
  seen : NameMap (Array Name) := {}
  axioms : NameSet := {}

/-- Adds the axioms `c` depends on to `axioms`, and records them in `seen`.
A declaration is marked seen before its dependencies are walked, which ends
the walk at the cycle between an inductive type and its constructors. -/
partial def walk (env : Environment) (c : Name) : StateM Walk Unit := do
  if let some axs := (← get).seen.find? c then
    modify fun w => { w with axioms := axs.foldl NameSet.insert w.axioms }
    return
  let outer := (← get).axioms
  modify fun w => { w with axioms := {}, seen := w.seen.insert c #[] }
  let uses (e : Expr) : StateM Walk Unit := e.getUsedConstants.forM (walk env)
  match env.find? c with
  | some (.axiomInfo v) =>
    modify fun w => { w with axioms := w.axioms.insert c }
    uses v.type
  | some (.defnInfo v) => uses v.type *> uses v.value
  | some (.thmInfo v) => uses v.type *> uses v.value
  | some (.opaqueInfo v) => uses v.type *> uses v.value
  | some (.ctorInfo v) => uses v.type
  | some (.recInfo v) => uses v.type
  | some (.inductInfo v) => uses v.type *> v.ctors.forM (walk env)
  | some (.quotInfo _) | none => pure ()
  let own := (← get).axioms.toArray.qsort Name.quickLt
  modify fun w => { seen := w.seen.insert c own, axioms := own.foldl NameSet.insert outer }

/-- Each of `names` that depends on an axiom outside `standard`, with those
axioms. The axioms are collected by walking the declarations' terms, not
read from the axioms the `.olean` files record. -/
def offenders (env : Environment) (names : Array Name) : Array (Name × Array Name) :=
  let env := env.setExporting false
  let step (n : Name) : StateM Walk (Option (Name × Array Name)) := do
    modify fun w => { w with axioms := {} }
    walk env n
    let bad := (← get).axioms.toArray.filter (!standard.contains ·)
    return if bad.isEmpty then none else some (n, bad.qsort Name.quickLt)
  (names.filterMapM step).run' {}

end UltrastateGraphTest.Axioms.Audit
