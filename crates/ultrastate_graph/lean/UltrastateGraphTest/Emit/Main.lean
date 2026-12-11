-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Emit.Module
import UltrastateGraphTest.Emit.Registry

/-! `lake exe emit <core>`: the Rust module of a core of the registry, on
standard output; a refusal, or the names of the cores, on standard error. -/

open UltrastateGraph.Emit
open UltrastateGraphTest.Emit.Registry

/-- Prints the module of the core named by the one argument; exits 1 if
there is no such core or the printer refuses it. -/
def main (args : List String) : IO UInt32 := do
  let names := ", ".intercalate (cores.map (·.1))
  match args with
  | [name] =>
    match core? name with
    | some p =>
      match moduleText name p with
      | .ok text => IO.print text; pure 0
      | .error why => IO.eprintln s!"emit: {why}"; pure 1
    | none => IO.eprintln s!"emit: no core `{name}`; the cores are {names}"; pure 1
  | _ => IO.eprintln s!"usage: lake exe emit <core>, a core of {names}"; pure 1
