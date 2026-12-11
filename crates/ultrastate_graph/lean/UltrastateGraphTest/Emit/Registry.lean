-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraphTest.Utils.Counter
import UltrastateGraphTest.Utils.History
import UltrastateGraphTest.Utils.Constructs
import UltrastateGraphTest.Core.NotationTest
import UltrastateGraphTest.Chart.MachineTest
import UltrastateGraphTest.Utils.Every
import UltrastateGraphTest.Utils.Lamp
import UltrastateGraphTest.Utils.Wide

/-! The cores and the machines `lake exe emit` prints, by name. -/

namespace UltrastateGraphTest.Emit.Registry

open UltrastateGraph.Core

/-- Each core's name and program. -/
def cores : List (String × Prog) :=
  [("counter", UltrastateGraphTest.Utils.Counter.prog),
   ("history", UltrastateGraphTest.Utils.History.prog),
   ("exprs", UltrastateGraphTest.Core.NotationTest.exprs),
   ("stmts", UltrastateGraphTest.Core.NotationTest.stmts),
   ("constructs", UltrastateGraphTest.Utils.Constructs.prog),
   ("wide", UltrastateGraphTest.Utils.Wide.prog)]

/-- The program named `name`. -/
def core? (name : String) : Option Prog :=
  (cores.find? (·.1 == name)).map (·.2)

/-- Each machine's name, and its program and chart. -/
def machines : List (String × UltrastateGraph.Chart.Machine) :=
  [("counter_machine", UltrastateGraphTest.Chart.MachineTest.machine),
   ("every_machine", UltrastateGraphTest.Utils.Every.machine),
   ("lamp_machine", UltrastateGraphTest.Utils.Lamp.machine)]

/-- The machine named `name`. -/
def machine? (name : String) : Option UltrastateGraph.Chart.Machine :=
  (machines.find? (·.1 == name)).map (·.2)

end UltrastateGraphTest.Emit.Registry
