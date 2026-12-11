-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Emit.Machine
import UltrastateGraph.Emit.Trace
import UltrastateGraphTest.Emit.Registry

/-! `lake exe emit <name>`: the Rust module of a core or a machine of the
registry, on standard output; a refusal, or the names it knows, on
standard error. `lake exe emit --list`: the names of the cores and the
machines, one per line, on standard output. `lake exe emit --trace <name>`:
its traceability table (G6), as Markdown, on standard output. -/

open UltrastateGraph.Emit
open UltrastateGraphTest.Emit.Registry

/-- Prints the module of the core or the machine named by the one
argument, or every name for `--list`; exits 1 if there is none of that
name or the printer refuses it. -/
def main (args : List String) : IO UInt32 := do
  if args == ["--list"] then
    (cores.map (·.1) ++ machines.map (·.1)).forM IO.println
    return 0
  if let ["--trace", name] := args then
    match core? name, machine? name with
    | some p, _ => IO.print (traceText name p); return 0
    | none, some m => IO.print (traceText name m.prog); return 0
    | none, none => IO.eprintln s!"emit: no core or machine `{name}`"; return 1
  let names := ", ".intercalate (cores.map (·.1) ++ machines.map (·.1))
  let text? : Option (M String) := match args with
    | [name] => match core? name, machine? name with
      | some p, _ => some (moduleText name p)
      | none, some m => some (machineText name m)
      | none, none => none
    | _ => none
  match args, text? with
  | _, some (.ok text) => IO.print text; pure 0
  | _, some (.error why) => IO.eprintln s!"emit: {why}"; pure 1
  | [name], none => IO.eprintln s!"emit: no core or machine `{name}`; there are {names}"; pure 1
  | _, none => IO.eprintln s!"usage: lake exe emit <name>, one of {names}"; pure 1
