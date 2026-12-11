-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Emit.Machine
import UltrastateGraphTest.Emit.Registry
import UltrastateGraphTest.Printers.Cases
import UltrastateGraphTest.Printers.Driver
import UltrastateGraphTest.Printers.MachineCases

/-! `lake exe cases <name>`: the printers' check cases of a core or a
machine of the registry, a machine's `start` and `dispatch` among them, on
standard output, and how many of each kind on
standard error. `lake exe cases --driver <name>`: the Rust driver its
generated module's cases run through. Both are of the erased program the
module is printed from. -/

open UltrastateGraph.Emit
open UltrastateGraphTest.Emit.Registry
open UltrastateGraphTest.Printers

/-- The erased program of the core or the machine named `name`, as
`lake exe emit` prints it, and the machine; or why there is none. -/
def program (name : String) :
    Except String (UltrastateGraph.Core.Prog × Option UltrastateGraph.Chart.Machine) :=
  match core? name, machine? name with
  | some p, _ => (moduleParts name p).map ((·.1, none))
  | none, some m =>
    match m.check with
    | .ok () => (moduleParts name m.prog).map ((·.1, some m))
    | .error why => .error s!"the machine `{name}` is refused: {why}"
  | none, none =>
    .error s!"no core or machine `{name}`; there are {", ".intercalate (cores.map (·.1) ++ machines.map (·.1))}"

/-- Prints the cases, or the driver for `--driver`, of the core or the
machine named; exits 1 if there is none of that name or the printer
refuses it. -/
def main (args : List String) : IO UInt32 := do
  let (driver, name) ← match args with
    | ["--driver", name] => pure (true, name)
    | [name] => pure (false, name)
    | _ => do
      IO.eprintln "usage: lake exe cases [--driver] <name>"
      return 1
  match program name with
  | .error why =>
    IO.eprintln s!"cases: {why}"
    pure 1
  | .ok (p, m?) =>
    if driver then
      IO.print (driverText name p m?)
    else
      let out ← IO.getStdout
      let t ← writeCases name p out
      IO.eprintln s!"cases: {name}: {t.domains} domain, {t.records} record, {t.states} state and {t.calls} call cases; Core.eval faults on {t.faults} calls"
      if let some m := m? then
        let mt ← writeMachineCases name p m out
        IO.eprintln s!"cases: {name}: {mt.starts} start and {mt.dispatches} dispatch cases; Lean faults on {mt.faults}"
    pure 0
