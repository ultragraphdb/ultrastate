-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraphTest.Utils.Counter
import UltrastateGraph.Core.Obligation

/-! Tests of the obligations of G3: functions proved obliged for every input
their types admit, and functions refused, naming the obligation and the
function. -/

namespace UltrastateGraphTest.Core.ObligationTest

open UltrastateGraph.Core
open UltrastateGraphTest.Utils.Counter

/-- A counter of one field and two increments, one below 9 only. -/
def mini : Prog where
  domains := [{ name := "Small", lo := 0, hi := 9 }]
  records := [{ name := "S", fields := [("n", .dom "Small")] }]
  enums := [{ name := "Ev", variants := [{ name := "Tick" }] }]
  state := "S"
  event := "Ev"
  output := "Ev"
  outbox := 0
  fns := [
    { name := "safeTick", kind := .action, body := [.ite (.bin .lt (.field .state "n") (.num 9 .u8)) [.assign (.field .state "n") (.bin .add (.field .state "n") (.num 1 .u8))] []] },
    { name := "tick", kind := .action, body := [.assign (.field .state "n") (.bin .add (.field .state "n") (.num 1 .u8))] }]

-- An increment below 9 only keeps every state in its domain.
theorem safeTick_obliged : mini.Obliged "safeTick" := by
  core_obligation [mini]

-- An increment of 9 leaves the domain: refused, naming G3.5 and the function.
/--
error: core_vc: obligation G3.5, every value assigned to a domain or a record in it unproved in function `tick`: a statement faults where the hypotheses hold
-/
#guard_msgs in
example : mini.Obliged "tick" := by
  core_obligation [mini]

set_option maxHeartbeats 1000000 in
-- Raising both bounds of `lo ≤ hi` in turn keeps the relation at the end.
theorem raise_obliged : prog.Obliged "raise" := by
  core_obligation [prog, small, node, st, n8]

-- A push to a log that may be full: refused, naming G3.6.
/--
error: core_vc: obligation G3.6, every sequence operation within its length and capacity unproved in function `add`: a statement faults where the hypotheses hold
-/
#guard_msgs in
example : prog.Obliged "add" := by
  core_obligation [prog, small, node, st, n8]

-- Raising the lower bound alone may break `lo ≤ hi`: refused, naming G3.5
-- and what the state at the action's end needs.
/--
error: core_obligation: obligation G3.5, every value assigned to a domain or a record in it, unproved in function "raiseLo": the state at the action's end needs
  ((0 ≤ w✝² ∧ w✝² ≤ 9) ∧ 0 ≤ w✝ ∧ w✝ ≤ 9) ∧ 5 ≤ w✝
-/
#guard_msgs in
example : prog.Obliged "raiseLo" := by
  core_obligation [prog, small, node, st, n8]

set_option maxHeartbeats 4000000 in
-- A count of three votes, each adding 1 to a `u8`, stays below its bound.
theorem count_obliged : prog.Obliged "count" := by
  core_obligation [prog, small, node, st, n8]

set_option maxHeartbeats 4000000 in
-- A vote sets one node's vote and reads the count, taken from
-- `count_obliged` rather than run; `n`, `lo` and `hi` keep their bounds and
-- `lo ≤ hi`.
theorem vote_obliged : prog.Obliged "vote" := by
  core_obligation [prog, small, node, st, n8] using [count_obliged]

end UltrastateGraphTest.Core.ObligationTest
