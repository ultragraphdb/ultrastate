-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraphTest.Axioms.Audit

/-! `lake exe axioms [module…]`: imports the modules, `UltrastateGraph` and
`UltrastateGraphTest` when none is named, and audits every declaration of
the libraries they belong to: those whose module's first name component is
a named module's. Each declaration that depends on an axiom beyond
`propext`, `Classical.choice` and `Quot.sound` is named on standard error,
with those axioms. -/

open Lean
open UltrastateGraphTest.Axioms.Audit

/-- Exits 0 when every audited declaration keeps to the standard axioms; 1
when one does not, or when no declaration was audited. -/
def main (args : List String) : IO UInt32 := do
  let mods := if args.isEmpty then [`UltrastateGraph, `UltrastateGraphTest]
    else args.map String.toName
  initSearchPath (← findSysroot)
  let env ← importModules (mods.toArray.map ({ module := · })) {}
  let roots := (mods.map Name.getRoot).eraseDups
  let names := audited env roots
  if names.isEmpty then
    IO.eprintln s!"axioms: no declaration of {roots} to audit"
    return 1
  let bad := offenders env names
  for (n, axs) in bad do
    IO.eprintln s!"axioms: {n} depends on {axs.toList}"
  if bad.isEmpty then
    IO.println s!"axioms: {names.size} declarations of {roots} depend on no axiom beyond {standard}"
    return 0
  IO.eprintln s!"axioms: {bad.size} of {names.size} declarations of {roots} depend on an axiom beyond {standard}"
  return 1
