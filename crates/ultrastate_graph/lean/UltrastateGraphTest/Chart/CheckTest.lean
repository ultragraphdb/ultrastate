-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Label
import UltrastateGraphTest.Chart.SemanticsTest

/-! Tests of `Chart.check`: the crate's test charts kept, and each rule of
S3 broken once, refused with its message. -/

namespace UltrastateGraphTest.Chart.CheckTest

open UltrastateGraph.Chart
open UltrastateGraphTest.Chart.SemanticsTest (qhsmtst lamp toaster every)

/-- The signals of `qhsmtst`'s event. -/
def qSigs : List String := ["A", "B", "C", "D", "E", "F", "G", "H", "I", "TERMINATE"]

/-- The signals of `every`'s event. -/
def eSigs : List String := ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L"]

-- The crate's test charts are well formed.
#guard qhsmtst.checks qSigs
#guard lamp.checks ["Switch", "Turn", "Tap"]
#guard toaster.checks ["OPEN", "TOAST", "BAKE", "OFF", "CLOSE"]
#guard every.checks eSigs
example : WellFormed lamp ["Switch", "Turn", "Tap"] := by decide

/-- The refusal of `c`, over `every`'s signals. -/
def refusal (c : Chart) (signals : List String := eSigs) : Option String :=
  match c.check signals with
  | .error m => some m
  | .ok () => none

/-- `every` with its states changed by `f`. -/
def everyWith (f : List StateDecl → List StateDecl) : Chart :=
  { every with states := f every.states }

/-- `every` with the state named `n` changed by `f`. -/
def edit (n : String) (f : StateDecl → StateDecl) : Chart :=
  everyWith (·.map fun d => if d.name == n then f d else d)

/-- The two-state chart `a` with substate `b`, `a`'s items given by `f`. -/
def two (f : StateDecl → StateDecl) (b : StateDecl := { name := "b", parent := some "a" }) : Chart where
  name := "Two"
  initial := { target := "a" }
  states := [f { name := "a", initial := some { target := "b" } }, b]

-- The two-state chart itself is well formed.
#guard refusal (two id) == none

-- A word of the notation as a name.
#guard refusal (edit "t" fun d => { d with entry := some "pass" }) ==
  some "`pass` is one of the notation's words"
#guard refusal (two fun d => { d with handlers := [⟨["A"], .choice none (.guard "else" (.stay none) (.else_ (.stay none)))⟩] }) ==
  some "`else` is one of the notation's words"

-- A name that is no identifier, which a label could not tell apart.
#guard refusal (edit "s1" fun d => { d with entry := some "a.b" }) == some "`a.b` is no identifier"
#guard refusal (edit "t" fun d => { d with handlers := [⟨["A"], .choice none (.guard "x]" (.stay none) (.else_ (.stay none)))⟩] }) ==
  some "`x]` is no identifier"
#guard refusal (edit "t" fun d => { d with entry := some "" }) == some "`` is no identifier"

-- More than 255 states.
#guard refusal { every with states := every.states ++ (List.range 250).map fun i => { name := s!"x{i}" } } ==
  some "a machine has at most 255 states"

-- A state declared twice.
#guard refusal (everyWith (· ++ [{ name := "t" }])) == some "state `t` is declared twice"

-- Parents: its own, none, declared after.
#guard refusal (edit "s1" fun d => { d with parent := some "s1" }) == some "state `s1` is its own parent"
#guard refusal (edit "s1" fun d => { d with parent := some "q" }) ==
  some "state `s1` has a parent that is no state: `q`"
#guard refusal (edit "s1" fun d => { d with parent := some "s2" }) ==
  some "state `s1` is declared before its parent `s2`"

-- The outline: `s2` after `s12`, then a substate of `s1` after `s21`.
#guard refusal (everyWith fun ss => ss.take 6 ++ [{ name := "s13", parent := some "s1" }] ++ ss.drop 6) ==
  some "state `s13` is declared after `s2`, which is not below its parent"

/-- A chain of 17 states, each the parent of the next. -/
def chain : Chart where
  name := "Deep"
  initial := { target := "l0" }
  states := (List.range 17).map fun i =>
    { name := s!"l{i}"
      parent := if i == 0 then none else some s!"l{i - 1}"
      initial := if i == 16 then none else some { target := s!"l{i + 1}" } }

-- The refusal names the first state between the parent and its child
-- that is not below the parent.
#guard refusal ({ name := "O", initial := { target := "a" }, states := [
    { name := "a", initial := some { target := "a1" } }, { name := "a1", parent := some "a" },
    { name := "x", initial := some { target := "x1" } }, { name := "x1", parent := some "x" },
    { name := "a2", parent := some "a" }] } : Chart) []  ==
  some "state `a2` is declared after `x`, which is not below its parent"

-- More than 15 levels.
#guard refusal chain == some "state `l16` lies more than 15 levels deep"

-- Targets that are no state.
#guard refusal { every with initial := { target := "q" } } ==
  some "the machine's initial transition leads to no state"
#guard refusal (edit "t" fun d => { d with handlers := [⟨["A"], .go "q" false none⟩] }) ==
  some "there is no state `q`"

-- Signals: none, unknown.
#guard refusal (edit "t" fun d => { d with handlers := [⟨[], .stay none⟩] }) ==
  some "state `t` has an item that names no signal"
#guard refusal (edit "t" fun d => { d with handlers := [⟨["Z"], .stay none⟩] }) ==
  some "state `t` handles `Z`, which is no signal"

-- A signal named twice, in one item and in two.
#guard refusal (edit "t" fun d => { d with handlers := [⟨["A", "A"], .stay none⟩] }) ==
  some "state `t` handles `A` twice"
#guard refusal (edit "t" fun d => { d with handlers := d.handlers ++ [⟨["J"], .stay none⟩] }) ==
  some "state `t` handles `J` twice"

-- A guard twice in one choice; once in each of two is kept.
#guard refusal (edit "t" fun d => { d with handlers :=
    [⟨["A"], .choice none (.guard "holds" (.stay none) (.guard "holds" (.stay none) (.else_ (.stay none))))⟩] }) ==
  some "state `t` has guard `holds` twice in a choice"
#guard refusal (edit "t" fun d => { d with handlers :=
    [⟨["A"], .choice none (.guard "holds" (.choice none (.guard "holds" (.stay none) (.else_ (.stay none))))
      (.else_ (.stay none)))⟩] }) == none

-- Choices nested more than 15 deep.
#guard refusal (edit "t" fun d => { d with handlers :=
    [⟨["A"], (List.range 16).foldl (fun o _ => .choice none (.else_ o)) (.stay none)⟩] }) ==
  some "state `t` has a choice nested more than 15 deep"

-- An initial transition not below its state; history defaults.
#guard refusal (two fun d => { d with initial := some { target := "a" } }) ==
  some "the initial transition of `a` does not lead below it"
#guard refusal (edit "s1" fun d => { d with history := some { memory := .shallow, default := "s21" } }) ==
  some "the history of `s1` has a default that is not a substate of it"
#guard refusal (edit "s" fun d => { d with history := some { memory := .deep, default := "t" } }) ==
  some "the history of `s` has a default that is not a substate of it"
#guard refusal (edit "s" fun d => { d with history := some { memory := .shallow, default := "s11" } }) ==
  some "the history of `s` has a default that is not a substate of it"

-- Substates without an initial transition; one in a leaf.
#guard refusal (two fun d => { d with initial := none }) ==
  some "state `a` has substates and no initial transition"
#guard refusal (two id { name := "b", parent := some "a", initial := some { target := "a" } }) ==
  some "the initial transition of `b` does not lead below it"
#guard refusal (edit "s21" fun d => { d with history := some { memory := .deep, default := "s21" } }) ==
  some "state `s21` has an initial transition or a history and no substates"

-- Into the history of a state that declares none.
#guard refusal (edit "t" fun d => { d with handlers := [⟨["A"], .go "s2" true none⟩] }) ==
  some "state `t` enters the history of `s2`, which declares none"

-- `pass` as all an item does, and after an action.
#guard refusal (edit "s11" fun d => { d with handlers := [⟨["G"], .pass⟩] }) ==
  some "state `s11` leaves `G` to its parent as all it does with it"
#guard refusal (edit "s11" fun d => { d with handlers := [⟨["G"], .choice none (.else_ .pass)⟩] }) ==
  some "state `s11` leaves `G` to its parent as all it does with it"
#guard refusal (edit "s11" fun d => { d with handlers :=
    [⟨["G"], .choice (some "act") (.guard "holds" (.stay none) (.else_ .pass))⟩] }) ==
  some "state `s11` leaves `G` to its parent after an action"

/-- One state with 256 items, each a choice of 256 guards and `else`:
66,050 rows. -/
def wide : Chart where
  name := "Wide"
  initial := { target := "w" }
  states := [{ name := "w", handlers := (List.range 256).map fun i =>
    ⟨[s!"S{i}"], .choice none ((List.range 256).foldl (fun bs j => .guard s!"g{j}" (.stay none) bs) (.else_ (.stay none)))⟩ }]

-- More than 65,535 rows.
#guard wide.rowCount == 66050
#guard refusal wide ((List.range 256).map (s!"S{·}")) == some "a machine has at most 65,535 rows"

-- A state no transition reaches.
#guard refusal (everyWith (· ++ [{ name := "u" }])) == some "state `u` cannot be reached"

/-! ### Labels -/

-- `every`'s outcomes, `pass` among them, as `GRAPH.label` prints them.
#guard every.outcomes.map Tran.label == [
  "s.E", "s.K", "s1.A", "s1.B", "s1.C", "s1.D",
  "s11.F[never]", "s11.F[holds][never]", "s11.F[holds][else]", "s11.F[else]", "s11.G",
  "s11.H[never]", "s11.H[holds]", "s11.H[else]",
  "s12.I", "s12.L", "s21.F", "s21.L",
  "t.I", "t.J", "t.A[holds]", "t.A[else]", "t.C"]

-- The theorem, applied: the lamp, well formed, lists no label twice.
example : lamp.outcomes.Nodup := Chart.labels_unique (signals := ["Switch", "Turn", "Tap"]) (by decide)
example : (lamp.outcomes.map Tran.label).Nodup :=
  Chart.labels_printed_unique lamp (signals := ["Switch", "Turn", "Tap"]) (by decide)

end UltrastateGraphTest.Chart.CheckTest
