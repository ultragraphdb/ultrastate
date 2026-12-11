-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraphTest.Utils.Counter
import UltrastateGraph.Core.Vc

/-! Tests of `core_vc`: a call's meaning proved for every input the
hypotheses admit, by the program logic's rules, one statement at a time. -/

namespace UltrastateGraphTest.Core.VcTest

open UltrastateGraph.Core
open UltrastateGraphTest.Utils.Counter

/-- `tick` adds one to every count below 9. -/
theorem tick_adds_one (n : Int) (h0 : 0 ≤ n) (h : n < 9) :
    eval prog "tick" (state n) tick = .ok ⟨state (n + 1), [], none⟩ := by
  core_vc [prog, state, tick, small, node, st, n8]

/-- The votes after node `who` voted, from none. -/
def marked (who : Int) : List Bool := [who = 0, who = 1, who = 2]

set_option maxHeartbeats 400000 in
/-- A vote by any node marks that node: an index known only by its domain. -/
theorem vote_marks (who : Int) (h0 : 0 ≤ who) (h : who ≤ 2) :
    eval prog "handle" (state 0) (vote who) = .ok ⟨state 0 (marked who), [], none⟩ := by
  core_vc [prog, state, vote, small, node, st, n8, marked]

/-- How many of three votes were cast. -/
def votes (b0 b1 b2 : Bool) : Int :=
  (if b0 then 1 else 0) + (if b1 then 1 else 0) + (if b2 then 1 else 0)

set_option maxHeartbeats 1000000 in
/-- `count` is `votes`, for every three votes: a loop assigning a local. -/
theorem count_is_votes (b0 b1 b2 : Bool) :
    eval prog "count" (state 0 [b0, b1, b2]) tick =
      .ok ⟨state 0 [b0, b1, b2], [], some (.int (votes b0 b1 b2) .u8)⟩ := by
  core_vc [prog, state, tick, small, node, st, n8, votes]

/-- The votes of `a` and `b`. -/
def two (a b : Int) : List Bool := [a = 0 ∨ b = 0, a = 1 ∨ b = 1, a = 2 ∨ b = 2]

set_option maxHeartbeats 1000000 in
/-- The second of two different votes emits `Quorum`: a call in a
condition, and an output. -/
theorem second_vote_emits (a b : Int) (ha : 0 ≤ a ∧ a ≤ 2) (hb : 0 ≤ b ∧ b ≤ 2) (hab : a ≠ b) :
    eval prog "handle" (state 0 [a = 0, a = 1, a = 2]) (vote b) =
      .ok ⟨state 0 (two a b), [.variant "Quorum" []], none⟩ := by
  core_vc [prog, state, vote, small, node, st, n8, two]

end UltrastateGraphTest.Core.VcTest
