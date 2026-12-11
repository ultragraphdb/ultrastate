-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Machine
import UltrastateGraphTest.Chart.SemanticsTest

/-!
A program for the machine of every kind (`SemanticsTest.every`): each
action of the chart pushes its code into a log, `first` also flips a flag
and emits `First`, and `act` emits `Acted`; the guard `holds` reads the
flag, and `never` never holds.
-/

namespace UltrastateGraphTest.Utils.Every

open UltrastateGraph.Core

/-- `state.f`. -/
def st (f : String) : Expr := .field .state f

/-- The code `k` pushed into the log. -/
def put (k : Int) : Stmt :=
  .assign (.field .state "log") (.push (st "log") (.num k .u8))

/-- An action of the chart that only pushes its code. -/
def says (name : String) (k : Int) : Fn := { name, kind := .action, body := [put k] }

/-- Each action of the chart and its code, in the chart's order. -/
def codes : List (String × Int) :=
  [("begin", 1), ("s_in", 2), ("s_out", 3), ("s_init", 4), ("s1_in", 5), ("s1_out", 6),
   ("s11_in", 7), ("s11_out", 8), ("s12_in", 9), ("s12_out", 10), ("s2_in", 11), ("s2_out", 12),
   ("s21_in", 13), ("s21_out", 14), ("t_in", 15), ("t_out", 16)]

def prog : Prog := {
  domains := [{ name := "Code", lo := 0, hi := 31 }]
  records := [{ name := "S", fields := [("log", .seq (.dom "Code") 16), ("flag", .bool)] }]
  enums := [{ name := "Ev", variants := ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L"].map
                fun n => { name := n } },
            { name := "Out", variants := [{ name := "First" }, { name := "Acted" }] }]
  state := "S", event := "Ev", output := "Out", outbox := 2
  fns := codes.map (fun (n, k) => says n k) ++ [
    { name := "act", kind := .action, body := [put 17, .emit (.variant "Out" "Acted" [])] },
    { name := "first", kind := .action,
      body := [put 18, .assign (.field .state "flag") (.not (st "flag")), .emit (.variant "Out" "First" [])] },
    { name := "holds", result := some (.bool, st "flag") },
    { name := "never", result := some (.bool, .bool false) }]
}

/-- The machine of every kind on `prog`. -/
def machine : UltrastateGraph.Chart.Machine := { prog, chart := UltrastateGraphTest.Chart.SemanticsTest.every }

/-- The state with the codes `log` and the flag. -/
def state (log : List Int) (flag : Bool) : Val :=
  .record "S" [.seq 16 (log.map (.int · .u8)), .bool flag]

/-- The event of signal `n`. -/
def ev (n : String) : Val := .variant n []

end UltrastateGraphTest.Utils.Every
