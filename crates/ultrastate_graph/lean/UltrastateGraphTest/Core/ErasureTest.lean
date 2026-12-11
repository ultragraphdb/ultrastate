-- Copyright (c) 2026. Marvin Hansen. All Rights Reserved.
--
-- Licensed under the Apache License, Version 2.0 (the "License").
-- SPDX-License-Identifier: Apache-2.0
import UltrastateGraphTest.Utils.History
import UltrastateGraph.Core.Erasure

/-! Tests of `eval_erase`: what is proved of a program with ghost fields,
carried over to the program without them. -/

namespace UltrastateGraphTest.Core.ErasureTest

open UltrastateGraph.Core
open UltrastateGraphTest.Utils.History

/-- Adding `v` records it in the history, for every value: each value's
run computed by the kernel. -/
theorem add_records (v : Int) (h0 : 0 ≤ v) (h : v ≤ 9) :
    eval prog "handle" (state 0) (add v) = .ok ⟨state v [v], [.variant "Sum" [.int v .u8]], none⟩ := by
  have : v = 0 ∨ v = 1 ∨ v = 2 ∨ v = 3 ∨ v = 4 ∨ v = 5 ∨ v = 6 ∨ v = 7 ∨ v = 8 ∨ v = 9 := by
    omega
  rcases this with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> rfl

/-- The erased program, on the erased state, gives the same total and
output, for every value: `add_records` carried over by `eval_erase_ok`. -/
theorem erased_adds (v : Int) (h0 : 0 ≤ v) (h : v ≤ 9) :
    eval prog.erase "handle" ((state 0).erase prog) (add v) =
      .ok ⟨.record "S" [.int v .u8, Val.erased], [.variant "Sum" [.int v .u8]], none⟩ := by
  have := eval_erase_ok (args := []) (by decide) (add_records v h0 h)
  simpa [add, state, prog, stateRec, Outcome.erase, Val.eraseRecord, Val.eraseFields, Prog.record?,
    RecDecl.isGhost] using this

/-- A fault outside a ghost update is the erased program's fault. -/
example : eval prog.erase "handle" ((state 0).erase prog) ((Val.variant "Add" [.int 10 .u8]).erase prog) =
    .error (.type_ "handle" "an event that is no value of `Ev`") :=
  eval_erase_error (args := []) (by decide) rfl rfl

/-- `History.prog` with an action that sets the total outside its domain. -/
def overflowing : Prog :=
  withFn { name := "over", kind := .action, body := [.assign (.field .state "n") (.num 10 .u8)] }

/-- A fault in a function's body, outside a ghost update, is the erased
program's fault. -/
example : eval overflowing.erase "over" ((state 0).erase overflowing) ((add 1).erase overflowing) =
    .error (.domain "over") :=
  eval_erase_error (args := []) (by decide) rfl rfl

end UltrastateGraphTest.Core.ErasureTest
