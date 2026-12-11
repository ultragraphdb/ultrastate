-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Semantics

/-!
The dispatch flattened: for each leaf and signal, a tree of what one event
does, computed from the chart alone. Its nodes are the actions before
choices, the guards in order, and the outcomes: a `pass`, followed by what
the parent does; an internal transition; a transition with its exits, its
action and its entries, and how its target lands: at a leaf known from the
chart, or, through history, at a leaf chosen by what the target remembers,
one case for each thing it can remember. `flatten_dispatch` proves that
running the tree is `dispatch`, for every chart, configuration and state.
The emitter prints the tree as a `match` on leaf and signal.
-/

namespace UltrastateGraph.Chart

/-- Where a transition comes to rest: the steps down to its leaf, the leaf,
and what each state with history above it comes to remember. -/
abbrev Rest := List Step × String × List (String × String)

/-- How a transition's target lands: at a rest the chart fixes, or by what
state `state` remembers, one case for each thing it can remember and
`default` for nothing. -/
inductive Land where
  | fixed (rest : Rest)
  | recall (state : String) (default : Rest) (cases : List (String × Rest))
  deriving Repr, DecidableEq

/-- The rest a landing comes to, given what is remembered. -/
def Land.resolve (memory : List (String × String)) : Land → Rest
  | .fixed r => r
  | .recall t d cases =>
    match memory.lookup t with
    | some m => (cases.lookup m).getD d
    | none => d

/-- What one event does from one leaf. -/
inductive Flat where
  /-- No state handles it. -/
  | unhandled
  /-- An action before a choice, then the rest. -/
  | act (action : String) (next : Flat)
  /-- A guard: `yes` if it holds, else `no`. -/
  | test (guard : String) (yes no : Flat)
  /-- An internal transition, with its action. -/
  | stay (tran : Tran) (action : Option String)
  /-- A `pass`: the event left to the parent, whose handling is `next`. -/
  | pass (tran : Tran) (next : Flat)
  /-- A transition: its exits, action and entries, then its landing. -/
  | move (tran : Tran) (steps : List Step) (land : Land)
  deriving Repr, DecidableEq

namespace Chart

variable (c : Chart)

/-- Steps down to a leaf, with what each state with history above the
leaf comes to remember. -/
def rest (r : List Step × String) : Rest := (r.1, r.2, c.writes r.2)

/-- How a transition to `target` lands, through its history if asked. -/
def landing (target : String) (history : Bool) : Land :=
  match history, (c.decl? target).bind (·.history) with
  | true, some h =>
    .recall target (c.rest (c.resumeAt target h.default))
      ((c.candidates target).map fun m => (m, c.rest (c.resumeAt target m)))
  | _, _ => .fixed (c.rest (c.descend target))

variable (leaf s sig : String) (k : Flat)

mutual
/-- Outcome `o` of state `s`'s item whose first signal is `sig`, from
`leaf`, reached through guards `gs`; `k` if it passes. -/
def flatOutcome (gs : List String) : Outcome → Flat
  | .go t h a => .move ⟨s, sig, gs⟩ (c.transit leaf s t a) (c.landing t h)
  | .stay a => .stay ⟨s, sig, gs⟩ a
  | .pass => .pass ⟨s, sig, gs⟩ k
  | .choice (some a) bs => .act a (flatBranches gs bs)
  | .choice none bs => flatBranches gs bs

/-- A choice's branches, in order. -/
def flatBranches (gs : List String) : Branches → Flat
  | .guard g o rest => .test g (flatOutcome (gs ++ [g]) o) (flatBranches gs rest)
  | .else_ o => flatOutcome (gs ++ ["else"]) o
end

/-- Signal `sig` from `leaf`, looked up in `ups` in turn. -/
def flatUp : List String → Flat
  | [] => .unhandled
  | u :: ups =>
    match (c.decl? u).bind (handler? · sig) with
    | none => flatUp ups
    | some h => c.flatOutcome leaf u (h.signals.headD sig) (flatUp ups) [] h.outcome

/-- What an event of signal `sig` does from `leaf`. -/
def flatten : Flat :=
  c.flatUp leaf sig (c.up leaf)

end Chart

/-- The tree run from `cfg` and `x`, without the chart: the outcome, the
configuration and the state after; none if no state handles the event. -/
def Flat.run {ε σ : Type} (fx : Effects ε σ) (cfg : Config) :
    Flat → σ → Except ε (Option (Tran × Config × σ))
  | .unhandled, _ => .ok none
  | .act a next, x => do next.run fx cfg (← fx.act a x)
  | .test g yes no, x => do if ← fx.guard g x then yes.run fx cfg x else no.run fx cfg x
  | .stay t a, x => do .ok (some (t, cfg, ← fx.runOpt a x))
  | .pass _ next, x => next.run fx cfg x
  | .move t ss land, x => do
    let (post, leaf, ws) := land.resolve cfg.memory
    let x ← fx.runSteps (ss ++ post) x
    .ok (some (t, { leaf, memory := ws.foldl (fun m (k, v) => remember1 m k v) cfg.memory }, x))

namespace Chart

variable (c : Chart)

/-- A list of keys, each paired with `f` of it, looked up. -/
theorem lookup_map_pair {β : Type} (f : String → β) (m : String) :
    ∀ xs : List String, (xs.map fun y => (y, f y)).lookup m = if xs.contains m then some (f m) else none
  | [] => rfl
  | y :: ys => by
    by_cases h : m = y
    · subst h; simp
    · have hb : (m == y) = false := by simp [h]
      simp only [List.map, List.lookup, hb, List.contains_cons, Bool.false_or]
      exact lookup_map_pair f m ys

/-- A landing resolves to where the semantics lands, with what is
remembered there. -/
theorem landing_resolve (memory : List (String × String)) (target : String) (history : Bool) :
    (c.landing target history).resolve memory = c.rest (c.land memory target history) := by
  cases history <;> cases hh : (c.decl? target).bind (·.history) <;>
    simp only [landing, land, hh, Land.resolve]
  rename_i h
  cases hm : memory.lookup target with
  | none => simp [resume, hm]
  | some m =>
    simp only [resume, hm, lookup_map_pair]
    by_cases hc : m ∈ c.candidates target <;> simp [hc]

/-- What follows an outcome: the event handled, or, passed, `k` run. -/
def Result.then {ε σ : Type} (k : σ → Except ε (Option (Tran × Config × σ))) :
    Result σ → Except ε (Option (Tran × Config × σ))
  | .passed x => k x
  | .done t cfg x => .ok (some (t, cfg, x))

variable {ε σ : Type} (fx : Effects ε σ) (cfg : Config) (s sig : String) (k : Flat)

mutual
theorem flatOutcome_run (gs : List String) : ∀ (o : Outcome) (x : σ),
    (c.flatOutcome cfg.leaf s sig k gs o).run fx cfg x =
      (c.outcome fx cfg s sig gs o x) >>= Result.then (k.run fx cfg)
  | .go t h a, x => by
    simp only [flatOutcome, Flat.run, outcome, landing_resolve, rest, remember]
    cases fx.runSteps (c.transit cfg.leaf s t a ++ (c.land cfg.memory t h).1) x <;> rfl
  | .stay a, x => by
    simp only [flatOutcome, Flat.run, outcome]
    cases fx.runOpt a x <;> rfl
  | .pass, x => rfl
  | .choice (some a) bs, x => by
    simp only [flatOutcome, Flat.run, outcome, Effects.runOpt]
    cases fx.act a x with
    | error e => rfl
    | ok y => exact flatBranches_run gs bs y
  | .choice none bs, x => by
    simp only [flatOutcome, outcome, Effects.runOpt]
    exact flatBranches_run gs bs x

theorem flatBranches_run (gs : List String) : ∀ (bs : Branches) (x : σ),
    (c.flatBranches cfg.leaf s sig k gs bs).run fx cfg x =
      (c.branches fx cfg s sig gs bs x) >>= Result.then (k.run fx cfg)
  | .guard g o rest, x => by
    simp only [flatBranches, Flat.run, branches]
    cases hg : fx.guard g x with
    | error e => rfl
    | ok b =>
      cases b
      · exact flatBranches_run gs rest x
      · exact flatOutcome_run (gs ++ [g]) o x
  | .else_ o, x => flatOutcome_run (gs ++ ["else"]) o x
end

theorem flatUp_run : ∀ (ups : List String) (x : σ),
    (c.flatUp cfg.leaf sig ups).run fx cfg x = c.lookup fx cfg sig ups x
  | [], _ => rfl
  | u :: ups, x => by
    simp only [flatUp, lookup]
    cases (c.decl? u).bind (handler? · sig) with
    | none => exact flatUp_run ups x
    | some h =>
      simp only
      rw [flatOutcome_run]
      cases c.outcome fx cfg u (h.signals.headD sig) [] h.outcome x with
      | error e => rfl
      | ok r =>
        cases r with
        | passed y => exact flatUp_run ups y
        | done t cfg' y => rfl

/-- The flat dispatch is the chart's semantics: from every configuration
and state, the tree for the leaf and the signal does what `dispatch`
does, for every chart. -/
theorem flatten_dispatch (x : σ) :
    (c.flatten cfg.leaf sig).run fx cfg x = c.dispatch fx cfg sig x :=
  c.flatUp_run fx cfg sig (c.up cfg.leaf) x

end Chart

end UltrastateGraph.Chart
