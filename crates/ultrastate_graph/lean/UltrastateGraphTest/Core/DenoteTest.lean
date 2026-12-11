-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraphTest.Utils.Counter
import UltrastateGraph.Core.Denote

/-! Tests of `core_denote`: a call's meaning proved for every input the
hypotheses admit. -/

namespace UltrastateGraphTest.Core.DenoteTest

open UltrastateGraph.Core
open UltrastateGraphTest.Utils.Counter

/-- `tick` adds one to every count below 9. -/
theorem tick_adds_one (n : Int) (h0 : 0 ≤ n) (h : n < 9) :
    eval prog "tick" (state n) tick = .ok ⟨state (n + 1), [], none⟩ := by
  core_denote [prog, state, tick, small, node, st, n8]

/-- At 9, `tick` would leave the domain (G3.5). -/
theorem tick_at_nine : eval prog "tick" (state 9) tick = .error (.domain "tick") := by
  core_denote [prog, state, tick, small, node, st, n8]

/-- A loop and a local it assigns, on votes given. -/
theorem count_two :
    (eval prog "count" (state 0 [false, true, true]) tick).map (·.result) = .ok (some (.int 2 .u8)) := by
  core_denote [prog, state, tick, small, node, st, n8]

/-- A value appended to a sequence below its capacity, for every value. -/
theorem add_appends (v : Int) (h0 : 0 ≤ v) (h : v ≤ 9) :
    (eval prog "handle" (state 0 (log := [4])) (add v)).map (·.state) = .ok (state 0 (log := [4, v])) := by
  core_denote [prog, state, add, small, node, st, n8]

/-- At its capacity, the sequence takes no more, for every value (G3.6). -/
theorem add_full (v : Int) (h0 : 0 ≤ v) (h : v ≤ 9) :
    eval prog "handle" (state 0 (log := [4, 5])) (add v) = .error (.capacity "add") := by
  core_denote [prog, state, add, small, node, st, n8]

end UltrastateGraphTest.Core.DenoteTest
