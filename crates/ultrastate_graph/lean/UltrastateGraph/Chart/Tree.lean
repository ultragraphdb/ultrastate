-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Syntax

/-!
A chart's states as a tree: parents, the states above a state, where a
transition's exits stop, and the states it enters. A walk up the tree takes
at most as many steps as the chart has states, so each function is total
on a chart whose parents form a cycle, which `WellFormed` refuses.
-/

namespace UltrastateGraph.Chart

namespace Chart

variable (c : Chart)

/-- The state named `n`. -/
def decl? (n : String) : Option StateDecl :=
  c.states.find? (·.name == n)

/-- The parent of state `n`, if it has one. -/
def parent? (n : String) : Option String :=
  (c.decl? n).bind (·.parent)

/-- `n` and the states above it, innermost first, at most `k` of them. -/
def upFrom : Nat → String → List String
  | 0, _ => []
  | k + 1, n =>
    n :: match c.parent? n with
      | some p => upFrom k p
      | none => []

/-- `n` and the states above it, innermost first. -/
def up (n : String) : List String :=
  c.upFrom c.states.length n

/-- Whether state `below` is state `above` or lies under it. -/
def within (below above : String) : Bool :=
  (c.up below).contains above

/-- Where the exits of a transition from `source` to `target` stop: the
states from the current leaf up to, not including, this one are exited,
and the states from below it down to the target entered; `none` above the
top states. A transition to its own source exits and enters it. -/
def pivot (source target : String) : Option String :=
  if source = target then c.parent? source
  else (c.up source).find? (c.within target ·)

/-- The states from below `above` down to `target`, outermost first: the
states a transition enters. -/
def path (above : Option String) (target : String) : List String :=
  ((c.up target).takeWhile (some · != above)).reverse

/-- The direct substates of `t`, in declaration order. -/
def children (t : String) : List String :=
  c.states.filterMap fun d => if d.parent == some t then some d.name else none

/-- Whether `n` has no substates. -/
def isLeaf (n : String) : Bool :=
  c.states.all (·.parent != some n)

/-- The leaves below `t`, in declaration order. -/
def leavesBelow (t : String) : List String :=
  c.states.filterMap fun d =>
    if d.name != t && c.within d.name t && c.isLeaf d.name then some d.name else none

/-- What `t`'s history may remember: a direct substate (shallow) or a leaf
below it (deep); nothing if it declares no history. -/
def candidates (t : String) : List String :=
  match (c.decl? t).bind (·.history) with
  | some ⟨.shallow, _⟩ => c.children t
  | some ⟨.deep, _⟩ => c.leavesBelow t
  | none => []

end Chart

end UltrastateGraph.Chart
