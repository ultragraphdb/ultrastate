-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraph.Core.Check

/-!
Size parameters. A core whose sizes vary (a cluster's number of nodes, a
log's capacity) is a family: a program for each value of its size's outer
domain. Array lengths, capacities and domains may depend on the size, and
a theorem of the core is proved for every size the outer domain holds.
The emitter prints one module for each size an example instantiates.
-/

namespace UltrastateGraph.Core

/-- A program for each value of `size`, its size parameter's outer
domain. -/
structure Family where
  size : Domain
  prog : Int → Prog

/-- The program of size `n`, if `n` lies in the outer domain. -/
def Family.at? (f : Family) (n : Int) : Option Prog :=
  if f.size.mem n then some (f.prog n) else none

/-- Whether the outer domain is one with at least one size, and `Core.check`
accepts the program of every size. -/
def Family.checks (f : Family) : Bool :=
  f.size.refusal.isNone && !f.size.values.isEmpty && f.size.values.all fun n => (f.prog n).checks

end UltrastateGraph.Core
