-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Chart.Machine
import UltrastateGraphTest.Chart.SemanticsTest

/-!
A program for the lamp (`SemanticsTest.lamp`), whose shallow history is
first followed with nothing remembered: each entry and exit action pushes
its code into a log, and `dark` emits `Dark`.
-/

namespace UltrastateGraphTest.Utils.Lamp

open UltrastateGraph.Core

/-- The code `k` pushed into the log. -/
def put (k : Int) : Stmt :=
  .assign (.field .state "log") (.push (.field .state "log") (.num k .u8))

def prog : Prog := {
  domains := [{ name := "Code", lo := 0, hi := 7 }]
  records := [{ name := "S", fields := [("log", .seq (.dom "Code") 4)] }]
  enums := [{ name := "Ev", variants := [{ name := "Switch" }, { name := "Turn" }, { name := "Tap" }] },
            { name := "Out", variants := [{ name := "Dark" }] }]
  state := "S", event := "Ev", output := "Out", outbox := 1
  fns := [
    { name := "lit", kind := .action, body := [put 1] },
    { name := "dark", kind := .action, body := [put 2, .emit (.variant "Out" "Dark" [])] },
    { name := "dimmed", kind := .action, body := [put 3] },
    { name := "full", kind := .action, body := [put 4] }]
}

/-- The lamp on `prog`. -/
def machine : UltrastateGraph.Chart.Machine := { prog, chart := UltrastateGraphTest.Chart.SemanticsTest.lamp }

/-- The state with the codes `log`. -/
def state (log : List Int) : Val := .record "S" [.seq 4 (log.map (.int · .u8))]

/-- The event of signal `n`. -/
def ev (n : String) : Val := .variant n []

end UltrastateGraphTest.Utils.Lamp
