-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Flat

/-! Tests of the notation's semantics (S1) and the flat dispatch, on QP's
`qhsmtst` against QP's own log, as the crate's Rust tests run it. -/

namespace UltrastateGraphTest.Chart.SemanticsTest

open UltrastateGraph.Chart

/-- QP's `QHsmTst`, as `tests/utils_tests/charts/qhsmtst.rs` declares it. -/
def qhsmtst : Chart where
  name := "QHsmTst"
  initial := { target := "s2", action := some "top_init" }
  states := [
    { name := "s", entry := some "s_entry", exit := some "s_exit"
      initial := some { target := "s11", action := some "s_init" }
      handlers := [
        ⟨["I"], .choice none (.guard "foo" (.stay (some "s_i")) (.else_ .pass))⟩,
        ⟨["E"], .go "s11" false (some "s_e")⟩,
        ⟨["TERMINATE"], .stay (some "terminate")⟩] },
    { name := "s1", parent := some "s", entry := some "s1_entry", exit := some "s1_exit"
      initial := some { target := "s11", action := some "s1_init" }
      handlers := [
        ⟨["I"], .stay (some "s1_i")⟩,
        ⟨["D"], .choice none (.guard "no_foo" (.go "s" false (some "s1_d")) (.else_ .pass))⟩,
        ⟨["A"], .go "s1" false (some "s1_a")⟩,
        ⟨["B"], .go "s11" false (some "s1_b")⟩,
        ⟨["F"], .go "s211" false (some "s1_f")⟩,
        ⟨["C"], .go "s2" false (some "s1_c")⟩] },
    { name := "s11", parent := some "s1", entry := some "s11_entry", exit := some "s11_exit"
      handlers := [
        ⟨["H"], .go "s" false (some "s11_h")⟩,
        ⟨["D"], .choice none (.guard "foo" (.go "s1" false (some "s11_d")) (.else_ .pass))⟩,
        ⟨["G"], .go "s211" false (some "s11_g")⟩] },
    { name := "s2", parent := some "s", entry := some "s2_entry", exit := some "s2_exit"
      initial := some { target := "s211", action := some "s2_init" }
      handlers := [
        ⟨["I"], .choice none (.guard "no_foo" (.stay (some "s2_i")) (.else_ .pass))⟩,
        ⟨["F"], .go "s11" false (some "s2_f")⟩,
        ⟨["C"], .go "s1" false (some "s2_c")⟩] },
    { name := "s21", parent := some "s2", entry := some "s21_entry", exit := some "s21_exit"
      initial := some { target := "s211", action := some "s21_init" }
      handlers := [
        ⟨["G"], .go "s1" false (some "s21_g")⟩,
        ⟨["A"], .go "s21" false (some "s21_a")⟩,
        ⟨["B"], .go "s211" false (some "s21_b")⟩] },
    { name := "s211", parent := some "s21", entry := some "s211_entry", exit := some "s211_exit"
      handlers := [
        ⟨["H"], .go "s" false (some "s211_h")⟩,
        ⟨["D"], .go "s21" false (some "s211_d")⟩] }]

/-- The context: QP's extended state variable, and what was displayed. -/
structure Tst where
  foo : Bool := false
  out : List String := []
  deriving Repr, DecidableEq

/-- What an action displays: `s1_entry` displays `s1-ENTRY`. -/
def shown (a : String) : String :=
  match a.splitOn "_" with
  | [x, y] => x ++ "-" ++ y.toUpper
  | _ => a

/-- The actions and guards of `Tst`. -/
def tst : Effects Unit Tst where
  guard g x := .ok (if g == "foo" then x.foo else !x.foo)
  act a x :=
    let foo := match a with
      | "s_i" | "s11_d" => false
      | "s1_d" | "s2_i" => true
      | _ => x.foo
    .ok { foo, out := x.out ++ [shown a] }

/-- QP's log in this crate's order: a transition's action after the exits,
not before them. -/
def reordered (qp : String) : List String :=
  let said := (qp.splitOn ";").filter (· ≠ "")
  let exits := ((said.drop 1).takeWhile (·.endsWith "-EXIT")).length
  match said with
  | a :: rest => rest.take exits ++ [a] ++ rest.drop exits
  | [] => []

/-- QP's log for `qhsmtst` (QP 8.1.5), as the crate's test holds it. -/
def qpLog : List (String × String) := [
  ("A", "s21-A;s211-EXIT;s21-EXIT;s21-ENTRY;s21-INIT;s211-ENTRY;"),
  ("B", "s21-B;s211-EXIT;s211-ENTRY;"),
  ("D", "s211-D;s211-EXIT;s21-INIT;s211-ENTRY;"),
  ("E", "s-E;s211-EXIT;s21-EXIT;s2-EXIT;s1-ENTRY;s11-ENTRY;"),
  ("I", "s1-I;"),
  ("F", "s1-F;s11-EXIT;s1-EXIT;s2-ENTRY;s21-ENTRY;s211-ENTRY;"),
  ("I", "s2-I;"),
  ("I", "s-I;"),
  ("F", "s2-F;s211-EXIT;s21-EXIT;s2-EXIT;s1-ENTRY;s11-ENTRY;"),
  ("A", "s1-A;s11-EXIT;s1-EXIT;s1-ENTRY;s1-INIT;s11-ENTRY;"),
  ("B", "s1-B;s11-EXIT;s11-ENTRY;"),
  ("D", "s1-D;s11-EXIT;s1-EXIT;s-INIT;s1-ENTRY;s11-ENTRY;"),
  ("D", "s11-D;s11-EXIT;s1-INIT;s11-ENTRY;"),
  ("E", "s-E;s11-EXIT;s1-EXIT;s1-ENTRY;s11-ENTRY;"),
  ("G", "s11-G;s11-EXIT;s1-EXIT;s2-ENTRY;s21-ENTRY;s211-ENTRY;"),
  ("H", "s211-H;s211-EXIT;s21-EXIT;s2-EXIT;s-INIT;s1-ENTRY;s11-ENTRY;"),
  ("H", "s11-H;s11-EXIT;s1-EXIT;s-INIT;s1-ENTRY;s11-ENTRY;"),
  ("C", "s1-C;s11-EXIT;s1-EXIT;s2-ENTRY;s2-INIT;s21-ENTRY;s211-ENTRY;"),
  ("G", "s21-G;s211-EXIT;s21-EXIT;s2-EXIT;s1-ENTRY;s1-INIT;s11-ENTRY;"),
  ("C", "s1-C;s11-EXIT;s1-EXIT;s2-ENTRY;s2-INIT;s21-ENTRY;s211-ENTRY;"),
  ("C", "s2-C;s211-EXIT;s21-EXIT;s2-EXIT;s1-ENTRY;s1-INIT;s11-ENTRY;")]

/-- Each event of `log` dispatched in turn, by `run`: whether each was
handled and displayed what the log says, and the configuration and the
context after. -/
def replay (run : Config → String → Tst → Except Unit (Option (Tran × Config × Tst)))
    (cfg : Config) (x : Tst) : List (String × String) → Option (Config × Tst)
  | [] => some (cfg, x)
  | (sig, qp) :: rest =>
    match run cfg sig { x with out := [] } with
    | .ok (some (_, cfg, y)) => if y.out == reordered qp then replay run cfg y rest else none
    | _ => none

-- Starting displays what QP's starts with.
#guard match qhsmtst.start tst {} with
  | .ok (cfg, x) => cfg.leaf == "s211" &&
      x.out == ["top-INIT", "s-ENTRY", "s2-ENTRY", "s2-INIT", "s21-ENTRY", "s211-ENTRY"]
  | .error _ => false

/-- Where starting leaves the chart. -/
def started : Config × Tst :=
  match qhsmtst.start tst {} with
  | .ok r => r
  | .error _ => ({ leaf := "" }, {})

-- Every event of QP's log, by the semantics, displays what QP's does, and
-- ends in `s11` with `foo` clear.
#guard match replay (fun cfg sig x => qhsmtst.dispatch tst cfg sig x) started.1 started.2 qpLog with
  | some (cfg, x) => cfg.leaf == "s11" && !x.foo
  | none => false

-- The same, by the flat dispatch.
#guard match replay (fun cfg sig x => (qhsmtst.flatten cfg.leaf sig).run tst cfg x)
    started.1 started.2 qpLog with
  | some (cfg, x) => cfg.leaf == "s11" && !x.foo
  | none => false

/-- `D` dispatched from `s11` with `foo` as given: the outcome's label. -/
def dFrom (foo : Bool) : Option String :=
  match qhsmtst.dispatch tst { leaf := "s11" } "D" { foo } with
  | .ok (some (t, _, _)) => some t.label
  | _ => none

-- `D` in `s11` with `foo` clear passes to `s1`, which takes it; with
-- `foo` set, `s11` takes it.
#guard dFrom false == some "s1.D[no_foo]"
#guard dFrom true == some "s11.D[foo]"

-- A signal no state names is unhandled, from every leaf.
#guard qhsmtst.states.all fun d =>
  match qhsmtst.dispatch tst { leaf := d.name } "Z" ({} : Tst) with
  | .ok none => true
  | _ => false

/-! ### History, on the lamp and the toaster of the crate's tests -/

/-- Actions that display what `shows` gives them, nothing for `""`; no
guards. -/
def says (shows : List (String × String)) : Effects Unit (List String) where
  guard _ _ := .ok true
  act a out :=
    let what := (shows.lookup a).getD a
    .ok (if what == "" then out else out ++ [what])

/-- Signals dispatched in turn from where `c` starts: for each, what was
displayed, or none if it was not handled; and the leaf after the last. -/
def said (c : Chart) (fx : Effects Unit (List String)) (sigs : List String) :
    List (Option (List String)) × String :=
  match c.start fx [] with
  | .error _ => ([], "")
  | .ok (cfg, _) =>
    let (outs, cfg) := sigs.foldl (init := (([] : List (Option (List String))), cfg))
      fun (outs, cfg) sig =>
        match c.dispatch fx cfg sig [] with
        | .ok (some (_, cfg', out)) => (outs ++ [some out], cfg')
        | _ => (outs ++ [none], cfg)
    (outs, cfg.leaf)

/-- The lamp, as `tests/utils_tests/charts/lamp.rs` declares it. -/
def lamp : Chart where
  name := "Light"
  initial := { target := "off" }
  states := [
    { name := "off", handlers := [⟨["Switch"], .go "on" true none⟩] },
    { name := "on", entry := some "lit", exit := some "dark"
      initial := some { target := "dim" }
      history := some { memory := .shallow, default := "bright" }
      handlers := [⟨["Switch"], .go "off" false none⟩] },
    { name := "dim", parent := some "on", entry := some "dimmed"
      handlers := [⟨["Turn"], .go "bright" false none⟩] },
    { name := "bright", parent := some "on", entry := some "full"
      handlers := [⟨["Turn", "Tap"], .go "dim" false none⟩] }]

/-- The lamp's display: only its entries say anything. -/
def lampSays : Effects Unit (List String) := says [("dark", "")]

-- Never entered: the history's default, not the initial transition.
#guard said lamp lampSays ["Switch"] == ([some ["lit", "full"]], "bright")

-- The history remembers across an exit; a signal `off` does not name is
-- unhandled.
#guard said lamp lampSays ["Switch", "Turn", "Switch", "Switch", "Switch", "Turn"] ==
  ([some ["lit", "full"], some ["dimmed"], some [], some ["lit", "dimmed"], some [], none], "off")

-- One item of two signals, taken by either, labelled by the first.
#guard (lamp.dispatch lampSays { leaf := "bright" } "Tap" []).toOption.join.map (·.1.label) ==
  some "bright.Turn"

/-- The toaster, as `tests/utils_tests/charts/toaster.rs` declares it. -/
def toaster : Chart where
  name := "Toaster"
  initial := { target := "doorClosed" }
  states := [
    { name := "doorClosed", entry := some "door_closed", exit := some "nothing"
      initial := some { target := "off" }
      history := some { memory := .shallow, default := "off" }
      handlers := [
        ⟨["OPEN"], .go "doorOpen" false none⟩, ⟨["TOAST"], .go "toasting" false none⟩,
        ⟨["BAKE"], .go "baking" false none⟩, ⟨["OFF"], .go "off" false none⟩] },
    { name := "heating", parent := some "doorClosed", entry := some "heater_on"
      exit := some "heater_off", initial := some { target := "toasting", action := some "heating_init" } },
    { name := "toasting", parent := some "heating", entry := some "toasting" },
    { name := "baking", parent := some "heating", entry := some "baking" },
    { name := "off", parent := some "doorClosed", entry := some "toaster_off" },
    { name := "doorOpen", entry := some "door_open_lamp_on", exit := some "lamp_off"
      handlers := [⟨["CLOSE"], .go "doorClosed" true none⟩] }]

/-- The toaster's display, as its context says it. -/
def toasterSays : Effects Unit (List String) := says [
  ("door_closed", "door-Closed"), ("nothing", ""), ("heater_on", "heater-On"),
  ("heater_off", "heater-Off"), ("heating_init", "heating-init"), ("toaster_off", "toaster-Off"),
  ("door_open_lamp_on", "door-Open,lamp-On"), ("lamp_off", "lamp-Off")]

-- Starting.
#guard (toaster.start toasterSays []).toOption.map (fun (cfg, out) => (cfg.leaf, out)) ==
  some ("off", ["door-Closed", "toaster-Off"])

-- It heats, opens, and closes into its history: `heating`, and by its
-- initial transition to `toasting`; from `doorClosed` to a state two below
-- it, `heating` is left and entered and `doorClosed` neither.
#guard said toaster toasterSays ["TOAST", "OPEN", "CLOSE", "BAKE", "OFF", "OPEN", "CLOSE", "CLOSE"] ==
  ([some ["heater-On", "toasting"], some ["heater-Off", "door-Open,lamp-On"],
    some ["lamp-Off", "door-Closed", "heater-On", "heating-init", "toasting"],
    some ["heater-Off", "heater-On", "baking"], some ["heater-Off", "toaster-Off"],
    some ["door-Open,lamp-On"], some ["lamp-Off", "door-Closed", "toaster-Off"], none], "off")

-- The flat dispatch says the same at every step of the toaster's run.
#guard
  let fx := toasterSays
  match toaster.start fx [] with
  | .error _ => false
  | .ok (cfg, _) =>
    (["TOAST", "OPEN", "CLOSE", "BAKE", "OFF", "OPEN", "CLOSE", "CLOSE"].foldl
      (init := (some cfg : Option Config)) fun cfg? sig =>
        cfg?.bind fun cfg =>
          let flat := (toaster.flatten cfg.leaf sig).run fx cfg []
          if flat.toOption == (toaster.dispatch fx cfg sig []).toOption then
            match flat with
            | .ok (some (_, cfg', _)) => some cfg'
            | _ => some cfg
          else none).isSome

/-- The machine of every kind, as `tests/utils_tests/charts/every.rs`
declares it. -/
def every : Chart where
  name := "Every"
  initial := { target := "s", action := some "begin" }
  states := [
    { name := "s", entry := some "s_in", exit := some "s_out"
      initial := some { target := "s11", action := some "s_init" }
      history := some { memory := .deep, default := "s21" }
      handlers := [⟨["E"], .go "t" false (some "act")⟩, ⟨["K"], .stay (some "act")⟩] },
    { name := "s1", parent := some "s", entry := some "s1_in", exit := some "s1_out"
      initial := some { target := "s11" }
      history := some { memory := .shallow, default := "s12" }
      handlers := [
        ⟨["A"], .go "s1" false (some "act")⟩, ⟨["B"], .go "s12" false (some "act")⟩,
        ⟨["C"], .go "s" false (some "act")⟩, ⟨["D"], .go "s21" false (some "act")⟩] },
    { name := "s11", parent := some "s1", entry := some "s11_in", exit := some "s11_out"
      handlers := [
        ⟨["F"], .choice (some "first")
          (.guard "never" (.go "t" false none)
            (.guard "holds" (.choice none (.guard "never" (.stay none) (.else_ (.go "s12" false (some "act")))))
              (.else_ (.stay none))))⟩,
        ⟨["G"], .stay none⟩,
        ⟨["H"], .choice none (.guard "never" .pass (.guard "holds" (.stay (some "act")) (.else_ .pass)))⟩] },
    { name := "s12", parent := some "s1", entry := some "s12_in", exit := some "s12_out"
      handlers := [⟨["I"], .go "s11" false none⟩, ⟨["L"], .go "s1" true (some "act")⟩] },
    { name := "s2", parent := some "s", entry := some "s2_in", exit := some "s2_out"
      initial := some { target := "s21" } },
    { name := "s21", parent := some "s2", entry := some "s21_in", exit := some "s21_out"
      handlers := [⟨["F"], .stay (some "act")⟩, ⟨["L"], .go "s" true (some "act")⟩] },
    { name := "t", entry := some "t_in", exit := some "t_out"
      handlers := [
        ⟨["I"], .go "s1" true none⟩, ⟨["J"], .go "s" true (some "act")⟩,
        ⟨["A", "B"], .choice none (.guard "holds" (.stay (some "act")) (.else_ (.stay none)))⟩,
        ⟨["C", "D"], .stay (some "act")⟩] }]

/-- `every`'s context: each action says its name; `never` never holds and
`holds` always does. -/
def everySays : Effects Unit (List String) where
  guard g _ := .ok (g != "never")
  act a out := .ok (out ++ [a])

-- Starting: the initial action, `s` entered, then its initial transition.
#guard (every.start everySays []).toOption.map (fun (cfg, out) => (cfg.leaf, out)) ==
  some ("s11", ["begin", "s_in", "s_init", "s1_in", "s11_in"])

-- Out of `s` and back through its deep history, to the leaf it was in;
-- an unhandled signal; then into the deep history of `s`, which stays
-- active, from below it.
#guard said every everySays ["D", "E", "J", "I", "L"] ==
  ([some ["s11_out", "s1_out", "act", "s2_in", "s21_in"],
    some ["s21_out", "s2_out", "s_out", "act", "t_in"],
    some ["t_out", "act", "s_in", "s2_in", "s21_in"],
    none,
    some ["s21_out", "s2_out", "act", "s2_in", "s21_in"]], "s21")

-- An action before a choice, then nested guards; `pass` past a guard that
-- fails, and a guard that holds.
#guard said every everySays ["F", "H"] ==
  ([some ["first", "s11_out", "act", "s12_in"], none], "s12")
#guard (every.dispatch everySays { leaf := "s11" } "F" []).toOption.join.map (·.1.label) ==
  some "s11.F[holds][else]"
#guard (every.dispatch everySays { leaf := "s11" } "H" []).toOption.join.map (·.1.label) ==
  some "s11.H[holds]"

-- Into the shallow history of `s1`, which stays active: `s12`, where it
-- is, is left and entered again, and `s1` neither.
#guard said every everySays ["B", "L"] ==
  ([some ["s11_out", "act", "s12_in"], some ["s12_out", "act", "s12_in"]], "s12")

end UltrastateGraphTest.Chart.SemanticsTest
