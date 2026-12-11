-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Tree

/-!
The notation's semantics (S1) as a function. A configuration is the
current leaf and what each state with history remembers. `start` enters
the chart; `dispatch` runs one event to completion. Guards and actions are
given by `Effects`, over any state `σ` and fault `ε`; a core gives its
`Core` functions.

A signal is looked up in the leaf, then in each parent in turn; the first
state that names it handles it, and `pass` leaves the event to the parent.
A transition runs its exits, innermost first, then its action, then its
entries, outermost first, then, from its target, the target's history or
its initial transitions down to a leaf; each state with history above that
leaf then remembers it. A remembered state that the history cannot hold
(`Chart.candidates`) counts as nothing remembered.
-/

namespace UltrastateGraph.Chart

/-- What a chart's guards and actions mean: a guard's answer, and an
action's effect, in state `σ`, either of which may fault with `ε`. -/
structure Effects (ε σ : Type) where
  guard : String → σ → Except ε Bool
  act : String → σ → Except ε σ

/-- An optional action run. -/
def Effects.runOpt {ε σ : Type} (fx : Effects ε σ) : Option String → σ → Except ε σ
  | some a, x => fx.act a x
  | none, x => .ok x

/-- One effect of a transition: a state exited, entered, or settled by its
initial transition, each with the action that runs, if any; or a named
action. -/
inductive Step where
  | exit (state : String) (action : Option String)
  | enter (state : String) (action : Option String)
  | begin (state : String) (action : Option String)
  | act (action : String)
  deriving Repr, DecidableEq

/-- The action a step runs, if any. -/
def Step.action : Step → Option String
  | .exit _ a | .enter _ a | .begin _ a => a
  | .act a => some a

/-- The steps run in order. -/
def Effects.runSteps {ε σ : Type} (fx : Effects ε σ) : List Step → σ → Except ε σ
  | [], x => .ok x
  | s :: ss, x => do fx.runSteps ss (← fx.runOpt s.action x)

/-- Where a chart is: its leaf, and what each state with history
remembers. -/
structure Config where
  leaf : String
  memory : List (String × String) := []
  deriving Repr, DecidableEq

/-- An outcome's identity: the state that handled the event, the first
signal of the item, and the guards on the way, `else` among them. -/
structure Tran where
  state : String
  signal : String
  guards : List String := []
  deriving Repr, DecidableEq

/-- The label `GRAPH.label` prints: `state.SIGNAL[guard]…`. -/
def Tran.label (t : Tran) : String :=
  t.state ++ "." ++ t.signal ++ String.join (t.guards.map fun g => "[" ++ g ++ "]")

/-- `memory` with `k` remembering `v`. -/
def remember1 (memory : List (String × String)) (k v : String) : List (String × String) :=
  (k, v) :: memory.filter (·.1 != k)

/-- How an outcome ended: the event left to the parent, or handled. -/
inductive Result (σ : Type) where
  | passed (s : σ)
  | done (tran : Tran) (cfg : Config) (s : σ)

namespace Chart

variable (c : Chart)

/-- State `s` exited. -/
def exitOf (s : String) : Step := .exit s ((c.decl? s).bind (·.exit))

/-- State `s` entered. -/
def enterOf (s : String) : Step := .enter s ((c.decl? s).bind (·.entry))

/-- State `s` settled by its initial transition. -/
def beginOf (s : String) : Step := .begin s (((c.decl? s).bind (·.initial)).bind (·.action))

/-- From `here`, by initial transitions down to a leaf, at most `k` of them:
each state's initial action, then the states down to its target entered;
the steps and the leaf. -/
def descendFrom : Nat → String → List Step × String
  | 0, here => ([], here)
  | k + 1, here =>
    match (c.decl? here).bind (·.initial) with
    | some i =>
      let (ss, leaf) := descendFrom k i.target
      (c.beginOf here :: (c.path (some here) i.target).map c.enterOf ++ ss, leaf)
    | none => ([], here)

/-- From `here` by initial transitions down to a leaf. -/
def descend (here : String) : List Step × String :=
  c.descendFrom c.states.length here

/-- From `target`, active, resumed here `to` below it: the states down to
`to` entered, then initial transitions down to a leaf. -/
def resumeAt (target to : String) : List Step × String :=
  let (ss, leaf) := c.descend to
  ((c.path (some target) to).map c.enterOf ++ ss, leaf)

/-- Where `target`'s history resumes: what it remembers, or its default. -/
def resume (memory : List (String × String)) (target : String) (h : History) : String :=
  match memory.lookup target with
  | some m => if (c.candidates target).contains m then m else h.default
  | none => h.default

/-- From `target`, just entered or active: through its history if asked
and it has one, else by initial transitions, down to a leaf. -/
def land (memory : List (String × String)) (target : String) (history : Bool) : List Step × String :=
  match history, (c.decl? target).bind (·.history) with
  | true, some h => c.resumeAt target (c.resume memory target h)
  | _, _ => c.descend target

/-- What each state with history above `leaf` comes to remember once
`leaf` is entered: the substate on the way (shallow) or `leaf` (deep). -/
def writes (leaf : String) : List (String × String) :=
  let ups := c.up leaf
  (ups.zip ups.tail).filterMap fun (below, here) =>
    match (c.decl? here).bind (·.history) with
    | some ⟨.shallow, _⟩ => some (here, below)
    | some ⟨.deep, _⟩ => some (here, leaf)
    | none => none

/-- `memory` once `leaf` is entered. -/
def remember (memory : List (String × String)) (leaf : String) : List (String × String) :=
  (c.writes leaf).foldl (fun m (k, v) => remember1 m k v) memory

/-- A transition's steps from `leaf`, handled by `source`, before its
target lands: exits, the action, then the states down to the target. -/
def transit (leaf source target : String) (action : Option String) : List Step :=
  let pv := c.pivot source target
  ((c.up leaf).takeWhile (some · != pv)).map c.exitOf ++ (action.map Step.act).toList ++
    (c.path pv target).map c.enterOf

/-- The chart started: its initial action, its target entered from the
outermost state down, then initial transitions down to a leaf. -/
def startSteps : List Step × String :=
  let (ss, leaf) := c.descend c.initial.target
  ((c.initial.action.map Step.act).toList ++ (c.path none c.initial.target).map c.enterOf ++ ss, leaf)

/-- The chart started from `x`: its configuration, and the state after. -/
def start {ε σ : Type} (fx : Effects ε σ) (x : σ) : Except ε (Config × σ) := do
  let (ss, leaf) := c.startSteps
  let x ← fx.runSteps ss x
  .ok ({ leaf, memory := c.remember [] leaf }, x)

/-- The item of `d` that names `sig`. -/
def handler? (d : StateDecl) (sig : String) : Option Handler :=
  d.handlers.find? (·.signals.contains sig)

variable {ε σ : Type} (fx : Effects ε σ) (cfg : Config) (s sig : String)

mutual
/-- Outcome `o` of state `s`'s item whose first signal is `sig`, reached
through guards `gs`, run from `x`. -/
def outcome (gs : List String) : Outcome → σ → Except ε (Result σ)
  | .go t h a, x => do
    let (post, leaf) := c.land cfg.memory t h
    let x ← fx.runSteps (c.transit cfg.leaf s t a ++ post) x
    .ok (.done ⟨s, sig, gs⟩ { leaf, memory := c.remember cfg.memory leaf } x)
  | .stay a, x => do
    let x ← fx.runOpt a x
    .ok (.done ⟨s, sig, gs⟩ cfg x)
  | .pass, x => .ok (.passed x)
  | .choice a bs, x => do
    let x ← fx.runOpt a x
    branches gs bs x

/-- A choice's branches, tried in order from `x`. -/
def branches (gs : List String) : Branches → σ → Except ε (Result σ)
  | .guard g o rest, x => do
    if ← fx.guard g x then outcome (gs ++ [g]) o x else branches gs rest x
  | .else_ o, x => outcome (gs ++ ["else"]) o x
end

/-- Signal `sig` looked up in `ups` in turn, from `x`: the outcome that
handled it, the configuration and the state after; none if no state did. -/
def lookup : List String → σ → Except ε (Option (Tran × Config × σ))
  | [], _ => .ok none
  | u :: ups, x =>
    match (c.decl? u).bind (handler? · sig) with
    | none => lookup ups x
    | some h => do
      match ← c.outcome fx cfg u (h.signals.headD sig) [] h.outcome x with
      | .passed x => lookup ups x
      | .done t cfg x => .ok (some (t, cfg, x))

/-- One event of signal `sig` run to completion from `cfg` and `x`. -/
def dispatch (x : σ) : Except ε (Option (Tran × Config × σ)) :=
  c.lookup fx cfg sig (c.up cfg.leaf) x

end Chart

end UltrastateGraph.Chart
