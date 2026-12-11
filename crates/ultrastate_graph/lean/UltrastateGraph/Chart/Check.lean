-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Tree

/-!
The notation's rules (S3) as a computable check: `Chart.check` gives the
first rule, in the order of `rules`, that a chart breaks, worded as Rust's
`checked()` words it, and `WellFormed` holds of a chart that breaks none.
A chart that breaks several rules may be refused here for another than
the one Rust names first. Each rule is a function of
its own giving its first offense, so a theorem can use one rule alone.
The rules that Rust's compiler enforces by its types (an unknown signal) are
here too, against the signals of the event; the order of a state's items
is the structure of `StateDecl`.
-/

namespace UltrastateGraph.Chart

/-- The first of `xs` that some later element repeats. -/
def firstDup : List String → Option String
  | [] => none
  | x :: xs => if xs.contains x then some x else firstDup xs

/-- The first message of `xs`. -/
def firstSome : List (Option String) → Option String
  | [] => none
  | some m :: _ => some m
  | none :: xs => firstSome xs

mutual
/-- The states an outcome leads to, each with whether through history. -/
def Outcome.targets : Outcome → List (String × Bool)
  | .go t h _ => [(t, h)]
  | .stay _ | .pass => []
  | .choice _ bs => bs.targets

/-- The states a choice's branches lead to. -/
def Branches.targets : Branches → List (String × Bool)
  | .guard _ o rest => o.targets ++ rest.targets
  | .else_ o => o.targets
end

mutual
/-- The guards and actions an outcome names. -/
def Outcome.names : Outcome → List String
  | .go _ _ a | .stay a => a.toList
  | .pass => []
  | .choice a bs => a.toList ++ bs.names

/-- The guards and actions a choice's branches name. -/
def Branches.names : Branches → List String
  | .guard g o rest => g :: o.names ++ rest.names
  | .else_ o => o.names
end

/-- The guards of a choice's own branches, in order. -/
def Branches.guards : Branches → List String
  | .guard g _ rest => g :: rest.guards
  | .else_ _ => []

mutual
/-- The first guard named twice in one choice of an outcome. -/
def Outcome.twice : Outcome → Option String
  | .choice _ bs => (firstDup (bs.guards ++ ["else"])).or bs.twice
  | _ => none

/-- The first guard named twice in one choice of the branches, or of a
choice nested in them. -/
def Branches.twice : Branches → Option String
  | .guard _ o rest => o.twice.or rest.twice
  | .else_ o => o.twice
end

mutual
/-- How deep choices nest in an outcome. -/
def Outcome.depth : Outcome → Nat
  | .choice _ bs => bs.depth + 1
  | _ => 0

/-- How deep choices nest in the branches. -/
def Branches.depth : Branches → Nat
  | .guard _ o rest => max o.depth rest.depth
  | .else_ o => o.depth
end

mutual
/-- The rows an outcome adds below its item's: one for each branch. -/
def Outcome.rows : Outcome → Nat
  | .choice _ bs => bs.rows
  | _ => 0

/-- The rows of a choice's branches. -/
def Branches.rows : Branches → Nat
  | .guard _ o rest => 1 + o.rows + rest.rows
  | .else_ o => 1 + o.rows
end

mutual
/-- Whether an outcome passes after an action, `acted` telling whether
one ran on the way to it. -/
def Outcome.passesActed (acted : Bool) : Outcome → Bool
  | .pass => acted
  | .choice a bs => bs.passesActed (acted || a.isSome)
  | _ => false

/-- Whether a branch passes after an action. -/
def Branches.passesActed (acted : Bool) : Branches → Bool
  | .guard _ o rest => o.passesActed acted || rest.passesActed acted
  | .else_ o => o.passesActed acted
end

mutual
/-- Whether every way through an outcome passes. -/
def Outcome.onlyPasses : Outcome → Bool
  | .pass => true
  | .choice _ bs => bs.onlyPasses
  | _ => false

/-- Whether every branch only passes. -/
def Branches.onlyPasses : Branches → Bool
  | .guard _ o rest => o.onlyPasses && rest.onlyPasses
  | .else_ o => o.onlyPasses
end

namespace Chart

variable (c : Chart)

/-- Every name the chart gives: states, signals, guards and actions. -/
def allNames : List String :=
  c.initial.action.toList ++ c.states.flatMap fun d =>
    d.name :: d.entry.toList ++ d.exit.toList ++ (d.initial.bind (·.action)).toList ++
      d.handlers.flatMap fun h => h.signals ++ h.outcome.names

/-- The states' names, in order. -/
def names : List String := c.states.map (·.name)

/-- How many rows Rust's `GRAPH` has for the chart. -/
def rowCount : Nat :=
  1 + (c.states.map fun d =>
    1 + d.entry.toList.length + d.exit.toList.length + d.initial.toList.length +
      d.history.toList.length + (d.handlers.map fun h => 1 + h.outcome.rows).sum).sum

/-- No name is a word of the notation. -/
def ruleWords : Option String :=
  (c.allNames.find? (words.contains ·)).map fun w => s!"`{w}` is one of the notation's words"

/-- Every name is an identifier: an ASCII letter or `_`, then ASCII
letters, digits and `_`. -/
def ruleNames : Option String :=
  (c.allNames.find? (!isIdent ·)).map fun n => s!"`{n}` is no identifier"

/-- At most 255 states. -/
def ruleStates : Option String :=
  if c.states.length > 255 then some "a machine has at most 255 states" else none

/-- No state is declared twice. -/
def ruleTwice : Option String :=
  (firstDup c.names).map fun n => s!"state `{n}` is declared twice"

/-- Every parent is a state declared before its child. -/
def ruleParents : Option String :=
  (c.states.zipIdx).findSome? fun (d, i) =>
    d.parent.bind fun p =>
      if p == d.name then some s!"state `{d.name}` is its own parent"
      else match c.names.idxOf? p with
        | none => some s!"state `{d.name}` has a parent that is no state: `{p}`"
        | some j => if j < i then none else some s!"state `{d.name}` is declared before its parent `{p}`"

/-- Every state between a state's parent and the state lies below the
parent: the declaration is the outline. The refusal names the first that
does not. -/
def ruleOutline : Option String :=
  c.states.zipIdx.findSome? fun (d, i) =>
    d.parent.bind fun p =>
      (c.names.idxOf? p).bind fun j =>
        (((c.states.drop (j + 1)).take (i - j - 1)).find? (!c.within ·.name p)).map fun b =>
          s!"state `{d.name}` is declared after `{b.name}`, which is not below its parent"

/-- No state lies more than 15 levels below a top state. -/
def ruleLevels : Option String :=
  c.states.findSome? fun d =>
    if (c.up d.name).length > 16 then some s!"state `{d.name}` lies more than 15 levels deep" else none

/-- Every target is a state. -/
def ruleTargets : Option String :=
  if !c.names.contains c.initial.target then some "the machine's initial transition leads to no state"
  else c.states.findSome? fun d =>
    let ts := (d.initial.map (·.target)).toList ++ (d.history.map (·.default)).toList ++
      d.handlers.flatMap fun h => h.outcome.targets.map (·.1)
    (ts.find? (!c.names.contains ·)).map fun t => s!"there is no state `{t}`"

/-- Every item names a signal of the event, and at least one. -/
def ruleSignals (signals : List String) : Option String :=
  c.states.findSome? fun d =>
    d.handlers.findSome? fun h =>
      if h.signals.isEmpty then some s!"state `{d.name}` has an item that names no signal"
      else (h.signals.find? (!signals.contains ·)).map fun s =>
        s!"state `{d.name}` handles `{s}`, which is no signal"

/-- No state names a signal twice. -/
def ruleHandled : Option String :=
  c.states.findSome? fun d =>
    (firstDup (d.handlers.flatMap (·.signals))).map fun s => s!"state `{d.name}` handles `{s}` twice"

/-- No choice names a guard twice. -/
def ruleGuards : Option String :=
  c.states.findSome? fun d =>
    d.handlers.findSome? fun h =>
      h.outcome.twice.map fun g => s!"state `{d.name}` has guard `{g}` twice in a choice"

/-- No choice nests more than 15 deep. -/
def ruleNesting : Option String :=
  c.states.findSome? fun d =>
    if d.handlers.any (·.outcome.depth > 15) then
      some s!"state `{d.name}` has a choice nested more than 15 deep"
    else none

/-- An initial transition leads below its state; a shallow history's
default is a direct substate, a deep one's a state below. -/
def ruleBelow : Option String :=
  c.states.findSome? fun d =>
    let below (t : String) := t != d.name && c.within t d.name
    match d.initial, d.history with
    | some i, _ =>
      if !below i.target then some s!"the initial transition of `{d.name}` does not lead below it"
      else match d.history with
        | some ⟨.shallow, t⟩ =>
          if c.parent? t != some d.name then
            some s!"the history of `{d.name}` has a default that is not a substate of it"
          else none
        | some ⟨.deep, t⟩ =>
          if !below t then some s!"the history of `{d.name}` has a default that is not a substate of it"
          else none
        | none => none
    | none, _ => none

/-- A state has an initial transition exactly when it has substates, and
history only if it has substates. -/
def ruleInitial : Option String :=
  c.states.findSome? fun d =>
    if c.isLeaf d.name then
      if d.initial.isSome || d.history.isSome then
        some s!"state `{d.name}` has an initial transition or a history and no substates"
      else none
    else if d.initial.isNone then some s!"state `{d.name}` has substates and no initial transition"
    else none

/-- A transition enters only a history that is declared. -/
def ruleHistory : Option String :=
  c.states.findSome? fun d =>
    (d.handlers.flatMap (·.outcome.targets)).findSome? fun (t, h) =>
      if h && ((c.decl? t).bind (·.history)).isNone then
        some s!"state `{d.name}` enters the history of `{t}`, which declares none"
      else none

/-- `pass` comes after no action, and is not all an item does. -/
def rulePass : Option String :=
  c.states.findSome? fun d =>
    d.handlers.findSome? fun h =>
      let s := h.signals.headD ""
      if h.outcome.onlyPasses then
        some s!"state `{d.name}` leaves `{s}` to its parent as all it does with it"
      else if h.outcome.passesActed false then
        some s!"state `{d.name}` leaves `{s}` to its parent after an action"
      else none

/-- At most 65,535 rows. -/
def ruleRows : Option String :=
  if c.rowCount > 65535 then some "a machine has at most 65,535 rows" else none

/-- What reaching has found: the states reached, those a transition comes
to rest at, and those entered through their history. -/
structure Reach where
  reached : List String := []
  rests : List String := []
  recalled : List String := []
  deriving DecidableEq

/-- One round of reaching: each transition that can run leads to its
target, which it reaches with the states above it. -/
def reachStep (r : Reach) : Reach := Id.run do
  let mut r := r
  let lead := fun (r : Reach) (t : String) (history : Bool) =>
    let r := { r with reached := r.reached ++ (c.up t).filter (!r.reached.contains ·) }
    if history then
      if r.recalled.contains t then r else { r with recalled := r.recalled ++ [t] }
    else if r.rests.contains t then r else { r with rests := r.rests ++ [t] }
  r := lead r c.initial.target false
  for d in c.states do
    if r.rests.contains d.name then
      if let some i := d.initial then r := lead r i.target false
    if r.recalled.contains d.name then
      if let some h := d.history then r := lead r h.default false
    if r.reached.contains d.name then
      for (t, h) in d.handlers.flatMap (·.outcome.targets) do r := lead r t h
      -- A substate a shallow history remembers comes to rest when recalled.
      if let some p := d.parent then
        if r.recalled.contains p && ((c.decl? p).bind (·.history)).map (·.memory) == some .shallow then
          if !r.rests.contains d.name then r := { r with rests := r.rests ++ [d.name] }
  return r

/-- Reaching repeated until it finds nothing new, at most `k` rounds. -/
def reachFrom : Nat → Reach → Reach
  | 0, r => r
  | k + 1, r => let r' := c.reachStep r; if r' == r then r else reachFrom k r'

/-- Every state is reached from the machine's initial transition. -/
def ruleReached : Option String :=
  let r := c.reachFrom (3 * c.states.length + 1) {}
  (c.names.find? (!r.reached.contains ·)).map fun n => s!"state `{n}` cannot be reached"

/-- The rules in the order they are checked; the first message is the
chart's refusal. -/
def rules (signals : List String) : List (Option String) :=
  [c.ruleWords, c.ruleNames, c.ruleStates, c.ruleTwice, c.ruleParents, c.ruleOutline, c.ruleLevels,
   c.ruleTargets, c.ruleSignals signals, c.ruleHandled, c.ruleGuards, c.ruleNesting,
   c.ruleBelow, c.ruleInitial, c.ruleHistory, c.rulePass, c.ruleRows, c.ruleReached]

/-- The first rule the chart breaks, given the signals of its event. -/
def check (signals : List String) : Except String Unit :=
  match firstSome (c.rules signals) with
  | some m => .error m
  | none => .ok ()

/-- Whether the chart breaks no rule. -/
def checks (signals : List String) : Bool :=
  (firstSome (c.rules signals)).isNone

end Chart

/-- A chart well formed over the signals of its event: it breaks none of
the notation's rules. -/
def WellFormed (c : Chart) (signals : List String) : Prop :=
  c.checks signals = true

instance (c : Chart) (signals : List String) : Decidable (WellFormed c signals) :=
  inferInstanceAs (Decidable (c.checks signals = true))

end UltrastateGraph.Chart
